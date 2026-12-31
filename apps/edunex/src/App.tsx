import { EyeOff } from "lucide-react";
import { useEffect, useState } from "react";
import {
  Monitor, ShieldCheck, WifiOff, Settings2,
} from "lucide-react";

import { invoke } from "@tauri-apps/api/core";
import TeacherDashboard from "./TeacherDashboard";
import StorageIndicator from "./components/StorageIndicator";
import { useStorageStatus } from "./hooks/useStorageStatus";
import logo from "./assets/edunex.svg";
import "./App.css";

type Access = { role: string; initialized: boolean; authenticated: boolean };
type Theme = "dark" | "light";
type Preference = Theme | "system";

function App() {
  const storageState = useStorageStatus();
  const [access, setAccess] = useState<Access | null>(null);
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);
  const [showPassword, setShowPassword] = useState(false);
  useEffect(() => {
    const hide = () => setShowPassword(false);
    window.addEventListener("blur", hide);
    return () => window.removeEventListener("blur", hide);
  }, []);
  async function refresh() {
    try { setAccess(await invoke<Access>("access_status")); }
    catch { setAccess(null); setError("No se pudo verificar la instalación."); }
  }
  useEffect(() => { void refresh(); const timer = window.setInterval(() => { void refresh(); }, 5000); return () => window.clearInterval(timer); }, []);
  async function logout() {
    setAccess(null);
    try { await invoke("logout_teacher"); await refresh(); }
    catch { setError("No se pudo cerrar la sesión. Cierra la aplicación."); }
  }
  const [preference, setPreference] = useState<Preference>("dark");

  const [systemDark, setSystemDark] = useState(
    () => window.matchMedia("(prefers-color-scheme: dark)").matches
  );

  useEffect(() => {
    const media = window.matchMedia("(prefers-color-scheme: dark)");

    const update = (event: MediaQueryListEvent) => {
      setSystemDark(event.matches);
    };

    media.addEventListener("change", update);

    return () => media.removeEventListener("change", update);
  }, []);

  const theme: Theme = preference === "system"
    ? systemDark ? "dark" : "light"
    : preference;

  function toggleTheme() {
    setPreference(theme === "dark" ? "light" : "dark");
  }

  function themeSelector() {
    return (
      <label className="theme-selector">
        <Settings2 size={16} />
        <select
          aria-label="Tema de la aplicación"
          value={preference}
          onChange={event =>
            setPreference(event.target.value as Preference)
          }
        >
          <option value="system">Automático</option>
          <option value="dark">Oscuro</option>
          <option value="light">Claro</option>
        </select>
      </label>
    );
  }

  if (access?.role === "teacher" && access.authenticated) {
    return (
      <TeacherDashboard
        theme={theme}
        toggleTheme={toggleTheme}
        onBack={() => { void logout(); }}
      />
    );
  }

  if (access?.role === "student") {
    return (
      <main className="app" data-theme={theme}>
        <header className="brandbar">
          

          <span className="brand-context">Modo estudiante</span>
          <span className="toolbar-spacer" />
          {themeSelector()}
        </header>

        <section className="student-page">
          <div className="student-panel">
            <div className="student-symbol">
              <Monitor size={42} strokeWidth={1.5} />
            </div>

            <h1>Disponible para el aula</h1>

            <p className="page-description">
              Este equipo podrá conectarse a un docente autorizado
              mediante la red local.
            </p>

            <div className="student-status">
              <WifiOff size={24} />
              <div>
                <strong>Sin conexión</strong>
                <p>No hay una sesión de aula activa.</p>
              </div>
            </div>

            <div className="student-status">
              <EyeOff size={24} />
              <div>
                <strong>Supervisión inactiva</strong>
                <p>No se está compartiendo la pantalla.</p>
              </div>
            </div>

            <div className="student-status">
              <ShieldCheck size={24} />
              <div>
                <strong>Vinculación pendiente</strong>
                <p>El equipo aún no está autorizado en un aula.</p>
              </div>
            </div>


          </div>
        </section>

        <footer className="statusbar">
          <span>Vista previa · Sin conexión real</span>
          <span className="toolbar-spacer" />
          <span>Edunex 0.1.0</span>
        </footer>
      </main>
    );
  }

  return (
    <main className="app" data-theme={theme}>
      <header className="brandbar">
        

        <span className="toolbar-spacer" />
        {themeSelector()}
      </header>

      <section className="welcome-page">
        <div className="welcome-content">
          <img className="welcome-logo" src={logo} alt="" />

          <h1>Bienvenido a Edunex</h1>

          <p className="page-description">Configuración y autenticación de desarrollo</p>
          {access?.role === "teacher" ? (
            <form className="access-form" onSubmit={async event => {
              event.preventDefault();
              const form = event.currentTarget;
              const data = new FormData(form);
              setBusy(true); setError("");
              try {
                const credentials = { username: String(data.get("username")), password: String(data.get("password")) };
                if (!access.initialized) await invoke("register_teacher", { ...credentials, displayName: String(data.get("displayName")) });
                else await invoke("login_teacher", credentials);
                await refresh();
              } catch (reason) { setError(String(reason)); }
              finally { form.reset(); setShowPassword(false); setBusy(false); }
            }}>
              <h2>{access.initialized ? "Iniciar sesión" : "Registrar primer docente"}</h2>
              <label>Usuario<input name="username" required minLength={3} maxLength={32} autoComplete="username" /></label>
              {!access.initialized && <label>Nombre<input name="displayName" required maxLength={100} /></label>}
              <label>Contraseña<span className="password-field"><input name="password" type={showPassword ? "text" : "password"} required minLength={access.initialized ? 1 : 12} maxLength={256} autoComplete={access.initialized ? "current-password" : "new-password"} /><button type="button" className="password-toggle" aria-label={showPassword ? "Ocultar contraseña" : "Mostrar contraseña"} aria-pressed={showPassword} onClick={() => setShowPassword(value => !value)}><svg
    className={`password-eye ${!showPassword ? "is-visible" : ""}`}
    width="18"
    height="18"
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth="2"
    strokeLinecap="round"
    strokeLinejoin="round"
    aria-hidden="true"
>
    <path d="M2 12s3.6-7 10-7 10 7 10 7-3.6 7-10 7-10-7-10-7Z" />
    <circle cx="12" cy="12" r="3" />
    <path
        className="password-eye-slash"
        d="M3 3L21 21"
        pathLength="1"
    />
</svg></button></span></label>
              <button className="secondary-button" disabled={busy}>{busy ? "Procesando…" : access.initialized ? "Entrar" : "Registrar"}</button>
            </form>
          ) : <p className="preview-notice">{access?.role === "unconfigured" ? "Instalación sin configurar. Usa el script de aprovisionamiento de desarrollo y reinicia Edunex." : access?.role === "invalid" ? "Configuración inválida. Acceso bloqueado." : "Verificando instalación…"}</p>}
          {error && <p role="alert" className="preview-notice">{error}</p>}
        </div>
      </section>

      <footer className="statusbar">
        <span>GNU GPL v3.0</span>
        <StorageIndicator state={storageState} />
        <span className="toolbar-spacer" />
        <span>Edunex 0.1.0</span>
      </footer>
    </main>
  );
}

export default App;
