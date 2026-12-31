import { invoke } from "@tauri-apps/api/core";

export interface StorageStatus {
  available: boolean;
  initialized: boolean;
  schemaVersion: number;
}

export async function getStorageStatus(): Promise<StorageStatus> {
  return invoke<StorageStatus>("storage_status");
}
