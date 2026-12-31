use std::{ffi::c_void, io, os::windows::ffi::OsStrExt, path::Path, ptr};

use windows_sys::Win32::{
    Foundation::LocalFree,
    Security::{
        ACL,
        Authorization::{GetNamedSecurityInfoW, GetSecurityInfo, SE_FILE_OBJECT},
        DACL_SECURITY_INFORMATION, IsValidSid, OWNER_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR,
        PSID,
    },
};

struct SecurityDescriptor(PSECURITY_DESCRIPTOR);

impl Drop for SecurityDescriptor {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                LocalFree(self.0.cast::<c_void>());
            }
        }
    }
}

/// Initial security inspection.
///
/// This verifies that Windows exposes a valid owner and a
/// discretionary ACL. It does not yet establish that the ACL
/// grants write access exclusively to trusted principals.
pub fn inspect_security_descriptor(path: &Path) -> io::Result<()> {
    let metadata = std::fs::symlink_metadata(path)?;

    use std::os::windows::fs::MetadataExt;

    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;

    if metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Reparse points are not accepted",
        ));
    }

    let mut wide_path: Vec<u16> = path.as_os_str().encode_wide().collect();

    if wide_path.contains(&0) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Invalid Windows path",
        ));
    }

    wide_path.push(0);

    let mut owner: PSID = ptr::null_mut();
    let mut dacl: *mut ACL = ptr::null_mut();
    let mut descriptor = SecurityDescriptor(ptr::null_mut());

    let result = unsafe {
        GetNamedSecurityInfoW(
            wide_path.as_ptr(),
            SE_FILE_OBJECT,
            OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION,
            &mut owner,
            ptr::null_mut(),
            &mut dacl,
            ptr::null_mut(),
            &mut descriptor.0,
        )
    };

    if result != 0 {
        return Err(io::Error::from_raw_os_error(result as i32));
    }

    if descriptor.0.is_null()
        || owner.is_null()
        || dacl.is_null()
        || unsafe { IsValidSid(owner) } == 0
    {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Missing or invalid security descriptor",
        ));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn existing_directory_has_security_descriptor() {
        let directory = tempfile::tempdir().unwrap();

        assert!(inspect_security_descriptor(directory.path()).is_ok());
    }

    #[test]
    fn existing_file_has_security_descriptor() {
        let directory = tempfile::tempdir().unwrap();
        let file = directory.path().join("configuration.json");

        std::fs::write(&file, "{}").unwrap();

        assert!(inspect_security_descriptor(&file).is_ok());
    }

    #[test]
    fn missing_file_is_rejected() {
        let directory = tempfile::tempdir().unwrap();
        let file = directory.path().join("missing.json");

        assert!(inspect_security_descriptor(&file).is_err());
    }

    #[test]
    #[ignore = "requires administrator-provisioned Windows lab"]
    fn provisioned_lab_configuration_can_be_inspected() {
        let root =
            std::path::PathBuf::from(std::env::var_os("ProgramData").unwrap()).join("Edunex-Lab");

        let configuration_directory = root.join("config");

        let configuration = configuration_directory.join("installation.json");

        for path in [
            root.as_path(),
            configuration_directory.as_path(),
            configuration.as_path(),
        ] {
            inspect_security_descriptor(path).unwrap();
        }

        let repository = super::super::ConfigurationRepository::new(&configuration);

        assert_eq!(
            repository.state(),
            super::super::InstallationState::Configured(super::super::InstallationRole::Student)
        );
    }
}

use windows_sys::Win32::Security::{
    ACCESS_ALLOWED_ACE, ACE_HEADER, GetAce, GetLengthSid, IsValidAcl,
};

const SYSTEM_SID: &[u8] = &[1, 1, 0, 0, 0, 0, 0, 5, 18, 0, 0, 0];

const ADMINISTRATORS_SID: &[u8] = &[1, 2, 0, 0, 0, 0, 0, 5, 32, 0, 0, 0, 32, 2, 0, 0];

// FILE_GENERIC_READ | FILE_GENERIC_EXECUTE.
const SAFE_READ_EXECUTE_MASK: u32 = 0x0012_00A9;

fn permission_denied(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, message)
}

fn trusted_sid(sid: &[u8]) -> bool {
    sid == SYSTEM_SID || sid == ADMINISTRATORS_SID
}

/// Accepts only ordinary allow entries.
/// Untrusted principals may receive read and execute permissions,
/// but never write, delete, ownership or ACL modification rights.
fn validate_access_mask(trusted: bool, mask: u32) -> io::Result<()> {
    if !trusted && mask & !SAFE_READ_EXECUTE_MASK != 0 {
        return Err(permission_denied(
            "Untrusted principal has excessive permissions",
        ));
    }

    Ok(())
}

/// Validates the owner and DACL of an individual filesystem object.
///
/// This is not yet a complete validation of its parent directories
/// or protection against path replacement.
pub fn validate_protected_object(path: &Path) -> io::Result<()> {
    inspect_security_descriptor(path)?;

    let mut wide_path: Vec<u16> = path.as_os_str().encode_wide().collect();

    wide_path.push(0);

    let mut owner: PSID = ptr::null_mut();
    let mut dacl: *mut ACL = ptr::null_mut();
    let mut descriptor = SecurityDescriptor(ptr::null_mut());

    let result = unsafe {
        GetNamedSecurityInfoW(
            wide_path.as_ptr(),
            SE_FILE_OBJECT,
            OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION,
            &mut owner,
            ptr::null_mut(),
            &mut dacl,
            ptr::null_mut(),
            &mut descriptor.0,
        )
    };

    if result != 0 {
        return Err(io::Error::from_raw_os_error(result as i32));
    }

    validate_descriptor(&descriptor, owner, dacl)
}

fn validate_descriptor(
    descriptor: &SecurityDescriptor,
    owner: PSID,
    dacl: *mut ACL,
) -> io::Result<()> {
    if descriptor.0.is_null()
        || owner.is_null()
        || dacl.is_null()
        || unsafe { IsValidSid(owner) } == 0
        || unsafe { IsValidAcl(dacl) } == 0
    {
        return Err(permission_denied("Invalid security descriptor or ACL"));
    }

    let owner_bytes =
        unsafe { std::slice::from_raw_parts(owner.cast::<u8>(), GetLengthSid(owner) as usize) };

    if !trusted_sid(owner_bytes) {
        return Err(permission_denied(
            "Filesystem object has an untrusted owner",
        ));
    }

    let ace_count = unsafe { (*dacl).AceCount };

    if ace_count == 0 {
        return Err(permission_denied("Empty DACL"));
    }

    for index in 0..u32::from(ace_count) {
        let mut raw_ace: *mut c_void = ptr::null_mut();

        if unsafe { GetAce(dacl, index, &mut raw_ace) } == 0 {
            return Err(io::Error::last_os_error());
        }

        if raw_ace.is_null() {
            return Err(permission_denied("Missing ACE"));
        }

        let header = unsafe { &*raw_ace.cast::<ACE_HEADER>() };

        // ACCESS_ALLOWED_ACE_TYPE.
        if header.AceType != 0 {
            return Err(permission_denied("Unsupported ACL entry type"));
        }

        let sid_offset = std::mem::offset_of!(ACCESS_ALLOWED_ACE, SidStart);

        let ace_size = usize::from(header.AceSize);

        if ace_size < sid_offset + 8 {
            return Err(permission_denied("Truncated ACE"));
        }

        let sid_pointer = unsafe { raw_ace.cast::<u8>().add(sid_offset) };

        let subauthority_count = unsafe { *sid_pointer.add(1) };

        let sid_size = 8 + usize::from(subauthority_count) * 4;

        if sid_size > ace_size - sid_offset {
            return Err(permission_denied("Truncated ACE SID"));
        }

        let sid: PSID = sid_pointer.cast();

        if unsafe { IsValidSid(sid) } == 0 {
            return Err(permission_denied("Invalid ACE SID"));
        }

        let sid_bytes = unsafe { std::slice::from_raw_parts(sid_pointer, sid_size) };

        let ace = unsafe { &*raw_ace.cast::<ACCESS_ALLOWED_ACE>() };

        validate_access_mask(trusted_sid(sid_bytes), ace.Mask)?;
    }

    Ok(())
}

#[cfg(test)]
mod protection_tests {
    use super::*;

    #[test]
    fn system_and_administrators_are_trusted() {
        assert!(trusted_sid(SYSTEM_SID));
        assert!(trusted_sid(ADMINISTRATORS_SID));
    }

    #[test]
    fn arbitrary_sid_is_not_trusted() {
        assert!(!trusted_sid(&[1, 2, 3, 4]));
    }

    #[test]
    fn untrusted_read_execute_is_allowed() {
        assert!(validate_access_mask(false, SAFE_READ_EXECUTE_MASK).is_ok());
    }

    #[test]
    fn untrusted_write_is_rejected() {
        assert!(validate_access_mask(false, 0x2).is_err());
    }

    #[test]
    fn untrusted_append_is_rejected() {
        assert!(validate_access_mask(false, 0x4).is_err());
    }

    #[test]
    fn untrusted_delete_is_rejected() {
        assert!(validate_access_mask(false, 0x0001_0000).is_err());
    }

    #[test]
    fn untrusted_delete_child_is_rejected() {
        assert!(validate_access_mask(false, 0x40).is_err());
    }

    #[test]
    fn untrusted_acl_modification_is_rejected() {
        assert!(validate_access_mask(false, 0x0004_0000).is_err());
    }

    #[test]
    fn untrusted_ownership_change_is_rejected() {
        assert!(validate_access_mask(false, 0x0008_0000).is_err());
    }

    #[test]
    fn untrusted_generic_write_is_rejected() {
        assert!(validate_access_mask(false, 0x4000_0000).is_err());
    }

    #[test]
    fn trusted_full_control_is_allowed() {
        assert!(validate_access_mask(true, 0x001F_01FF).is_ok());
    }

    #[test]
    fn ordinary_temporary_file_is_rejected() {
        let directory = tempfile::tempdir().unwrap();
        let file = directory.path().join("installation.json");

        std::fs::write(&file, "{}").unwrap();

        assert!(validate_protected_object(&file).is_err());
    }

    #[test]
    #[ignore = "requires administrator-provisioned Windows lab"]
    fn provisioned_lab_permissions_are_valid() {
        let root =
            std::path::PathBuf::from(std::env::var_os("ProgramData").unwrap()).join("Edunex-Lab");

        let config = root.join("config");
        let file = config.join("installation.json");

        for path in [&root, &config, &file] {
            validate_protected_object(path)
                .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        }
    }
}

use std::{
    fs::{File, OpenOptions},
    io::Read,
    os::windows::{
        fs::{MetadataExt, OpenOptionsExt},
        io::AsRawHandle,
    },
};

use super::InstallationConfiguration;

const PROTECTED_CONFIGURATION_MAX_BYTES: u64 = 4096;

fn validate_open_handle(file: &File) -> io::Result<()> {
    let metadata = file.metadata()?;

    if metadata.file_attributes() & 0x400 != 0 {
        return Err(permission_denied("Reparse points are not accepted"));
    }

    let mut owner: PSID = ptr::null_mut();
    let mut dacl: *mut ACL = ptr::null_mut();
    let mut descriptor = SecurityDescriptor(ptr::null_mut());

    let result = unsafe {
        GetSecurityInfo(
            file.as_raw_handle(),
            SE_FILE_OBJECT,
            OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION,
            &mut owner,
            ptr::null_mut(),
            &mut dacl,
            ptr::null_mut(),
            &mut descriptor.0,
        )
    };

    if result != 0 {
        return Err(io::Error::from_raw_os_error(result as i32));
    }

    validate_descriptor(&descriptor, owner, dacl)
}

fn open_protected_object(path: &Path, directory: bool) -> io::Result<File> {
    // FILE_FLAG_OPEN_REPARSE_POINT.
    let mut flags = 0x0020_0000;

    if directory {
        // FILE_FLAG_BACKUP_SEMANTICS.
        flags |= 0x0200_0000;
    }

    let file = OpenOptions::new()
        .read(true)
        // FILE_SHARE_READ: deny concurrent write/delete opens.
        .share_mode(1)
        .custom_flags(flags)
        .open(path)?;

    let metadata = file.metadata()?;

    if metadata.is_dir() != directory {
        return Err(permission_denied("Unexpected filesystem object type"));
    }

    validate_open_handle(&file)?;

    Ok(file)
}

/// Loads configuration from a protected installation root.
///
/// Keeps directory and file handles open during validation
/// and reading. The caller must supply a trusted root path.
/// Ancestors above that root require separate validation.
pub fn load_protected_configuration(root: &Path) -> io::Result<InstallationConfiguration> {
    if !root.is_absolute() {
        return Err(permission_denied("Installation root must be absolute"));
    }

    let _root_handle = open_protected_object(root, true)?;

    let config_directory = root.join("config");

    let _directory_handle = open_protected_object(&config_directory, true)?;

    let path = config_directory.join("installation.json");

    let file = open_protected_object(&path, false)?;

    let mut bytes = Vec::new();

    file.take(PROTECTED_CONFIGURATION_MAX_BYTES + 1)
        .read_to_end(&mut bytes)?;

    if bytes.len() as u64 > PROTECTED_CONFIGURATION_MAX_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Configuration exceeds maximum size",
        ));
    }

    let configuration: InstallationConfiguration =
        serde_json::from_slice(&bytes).map_err(|_| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "Malformed installation configuration",
            )
        })?;

    if !configuration.is_valid() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Invalid installation configuration",
        ));
    }

    Ok(configuration)
}

#[cfg(test)]
mod protected_loading_tests {
    use super::*;
    use crate::installation::{InstallationRole, InstallationState};

    #[test]
    fn relative_installation_root_is_rejected() {
        assert!(load_protected_configuration(Path::new("relative")).is_err());
    }

    #[test]
    fn missing_installation_root_is_rejected() {
        let directory = tempfile::tempdir().unwrap();

        assert!(load_protected_configuration(&directory.path().join("missing")).is_err());
    }

    #[test]
    fn unprotected_installation_root_is_rejected() {
        let directory = tempfile::tempdir().unwrap();
        let config = directory.path().join("config");

        std::fs::create_dir(&config).unwrap();

        let configuration = InstallationConfiguration::new(InstallationRole::Teacher);

        std::fs::write(
            config.join("installation.json"),
            serde_json::to_vec(&configuration).unwrap(),
        )
        .unwrap();

        assert!(load_protected_configuration(directory.path()).is_err());
    }

    #[test]
    #[ignore = "requires administrator-provisioned Windows lab"]
    fn protected_lab_configuration_can_be_loaded() {
        let root =
            std::path::PathBuf::from(std::env::var_os("ProgramData").unwrap()).join("Edunex-Lab");

        let configuration = load_protected_configuration(&root).unwrap();

        assert_eq!(
            configuration.state(),
            InstallationState::Configured(InstallationRole::Student)
        );

        assert!(configuration.identity().is_some());
    }
}

use std::path::{Component, PathBuf, Prefix};

/// Restricts installation paths to ordinary absolute local
/// drive paths without relative components or device prefixes.
pub fn validate_local_installation_path(path: &Path) -> io::Result<()> {
    let mut components = path.components();

    match components.next() {
        Some(Component::Prefix(prefix)) if matches!(prefix.kind(), Prefix::Disk(_)) => {}
        _ => {
            return Err(permission_denied("Only local drive paths are accepted"));
        }
    }

    if !matches!(components.next(), Some(Component::RootDir)) {
        return Err(permission_denied(
            "An absolute installation path is required",
        ));
    }

    let mut directory_count = 0;

    for component in components {
        match component {
            Component::Normal(name) => {
                let name = name.to_string_lossy();

                if name.contains(':') || name.ends_with('.') || name.ends_with(' ') {
                    return Err(permission_denied("Unsupported path component"));
                }

                directory_count += 1;
            }
            _ => {
                return Err(permission_denied(
                    "Relative path components are not accepted",
                ));
            }
        }
    }

    if directory_count == 0 {
        return Err(permission_denied(
            "A drive root cannot be an installation root",
        ));
    }

    Ok(())
}

/// Opens every ancestor and keeps its handle alive.
///
/// Rejects reparse points and prevents ordinary concurrent
/// rename/delete operations while the handles are held.
///
/// This checks path structure, not the complete ancestor
/// authorization policy.
fn open_installation_ancestors(root: &Path) -> io::Result<Vec<File>> {
    validate_local_installation_path(root)?;

    let mut current = PathBuf::new();
    let mut handles = Vec::new();

    for component in root.components() {
        current.push(component.as_os_str());

        if matches!(component, Component::Prefix(_)) {
            continue;
        }

        let handle = OpenOptions::new()
            .read(true)
            .share_mode(3)
            .custom_flags(0x0220_0000)
            .open(&current)?;

        let metadata = handle.metadata()?;

        if !metadata.is_dir() || metadata.file_attributes() & 0x400 != 0 {
            return Err(permission_denied("Unsafe installation ancestor"));
        }

        handles.push(handle);
    }

    Ok(handles)
}

/// Laboratory entry point combining structural path checks
/// with protected configuration loading.
///
/// Not a production trust anchor: ancestor ACLs and the
/// administrator-selected installation location still need
/// independent authorization.
pub fn load_checked_configuration(root: &Path) -> io::Result<InstallationConfiguration> {
    validate_installation_volume(root)?;
    let _ancestors = open_installation_ancestors(root)?;

    load_protected_configuration(root)
}

#[cfg(test)]
mod installation_path_tests {
    use super::*;

    #[test]
    fn system_drive_installation_path_is_accepted() {
        assert!(validate_local_installation_path(Path::new(r"C:\ProgramData\Edunex")).is_ok());
    }

    #[test]
    fn secondary_drive_installation_path_is_accepted() {
        assert!(validate_local_installation_path(Path::new(r"D:\Programas\Edunex")).is_ok());
    }

    #[test]
    fn relative_path_is_rejected() {
        assert!(validate_local_installation_path(Path::new(r"Edunex\config")).is_err());
    }

    #[test]
    fn drive_relative_path_is_rejected() {
        assert!(validate_local_installation_path(Path::new(r"D:Edunex")).is_err());
    }

    #[test]
    fn drive_root_is_rejected() {
        assert!(validate_local_installation_path(Path::new(r"D:\")).is_err());
    }

    #[test]
    fn network_path_is_rejected() {
        assert!(validate_local_installation_path(Path::new(r"\\server\share\Edunex")).is_err());
    }

    #[test]
    fn device_path_is_rejected() {
        assert!(validate_local_installation_path(Path::new(r"\\?\C:\Edunex")).is_err());
    }

    #[test]
    fn parent_traversal_is_rejected() {
        assert!(validate_local_installation_path(Path::new(r"C:\ProgramData\..\Edunex")).is_err());
    }

    #[test]
    fn alternate_data_stream_is_rejected() {
        assert!(validate_local_installation_path(Path::new(r"C:\Edunex:stream")).is_err());
    }

    #[test]
    fn trailing_dot_is_rejected() {
        assert!(validate_local_installation_path(Path::new(r"C:\Edunex.")).is_err());
    }

    #[test]
    fn trailing_space_is_rejected() {
        assert!(validate_local_installation_path(Path::new(r"C:\Edunex ")).is_err());
    }

    #[test]
    #[ignore = "requires administrator-provisioned Windows lab"]
    fn checked_lab_configuration_can_be_loaded() {
        let root = PathBuf::from(std::env::var_os("ProgramData").unwrap()).join("Edunex-Lab");

        let configuration = load_checked_configuration(&root).unwrap();

        assert_eq!(
            configuration.state(),
            crate::installation::InstallationState::Configured(
                crate::installation::InstallationRole::Student
            )
        );
    }
}

use windows_sys::Win32::Storage::FileSystem::{GetDriveTypeW, GetVolumeInformationW};

/// Requires a fixed drive with NTFS support.
pub fn validate_installation_volume(path: &Path) -> io::Result<()> {
    validate_local_installation_path(path)?;

    let mut components = path.components();

    let prefix = components
        .next()
        .ok_or_else(|| permission_denied("Missing drive prefix"))?;

    let mut volume = PathBuf::from(prefix.as_os_str());

    volume.push(r"\");

    let mut wide_volume: Vec<u16> = volume.as_os_str().encode_wide().collect();

    wide_volume.push(0);

    // DRIVE_FIXED = 3.
    let drive_type = unsafe { GetDriveTypeW(wide_volume.as_ptr()) };

    if drive_type != 3 {
        return Err(permission_denied("Installation requires a fixed drive"));
    }

    let mut filesystem = [0u16; 64];
    let mut filesystem_flags = 0u32;

    let result = unsafe {
        GetVolumeInformationW(
            wide_volume.as_ptr(),
            ptr::null_mut(),
            0,
            ptr::null_mut(),
            ptr::null_mut(),
            &mut filesystem_flags,
            filesystem.as_mut_ptr(),
            filesystem.len() as u32,
        )
    };

    if result == 0 {
        return Err(io::Error::last_os_error());
    }

    let length = filesystem
        .iter()
        .position(|value| *value == 0)
        .unwrap_or(filesystem.len());

    let name = String::from_utf16_lossy(&filesystem[..length]);

    // FILE_PERSISTENT_ACLS.
    const PERSISTENT_ACLS: u32 = 0x0000_0008;

    if !name.eq_ignore_ascii_case("NTFS") || filesystem_flags & PERSISTENT_ACLS == 0 {
        return Err(permission_denied(
            "Installation requires NTFS with persistent ACLs",
        ));
    }

    Ok(())
}

#[cfg(test)]
mod installation_volume_tests {
    use super::*;

    #[test]
    fn relative_volume_path_is_rejected() {
        assert!(validate_installation_volume(Path::new("Edunex")).is_err());
    }

    #[test]
    fn network_volume_path_is_rejected() {
        assert!(validate_installation_volume(Path::new(r"\\server\share\Edunex")).is_err());
    }

    #[test]
    fn device_volume_path_is_rejected() {
        assert!(validate_installation_volume(Path::new(r"\\?\C:\Edunex")).is_err());
    }

    #[test]
    #[ignore = "requires administrator-provisioned Windows lab"]
    fn lab_volume_supports_ntfs_protection() {
        let root = PathBuf::from(std::env::var_os("ProgramData").unwrap()).join("Edunex-Lab");

        validate_installation_volume(&root).unwrap();

        assert!(load_checked_configuration(&root).is_ok());
    }
}
