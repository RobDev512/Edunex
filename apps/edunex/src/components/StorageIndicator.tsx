import { Database, AlertCircle } from "lucide-react";
import type { StorageState } from "../hooks/useStorageStatus";

interface Props {
  state: StorageState;
}

export default function StorageIndicator({ state }: Props) {
  const message =
    state.phase === "loading"
      ? "Comprobando almacenamiento..."
      : state.phase === "ready"
        ? "Almacenamiento disponible"
        : "Almacenamiento no disponible";

  const Icon = state.phase === "error"
    ? AlertCircle
    : Database;

  return (
    <span
      className={`storage-indicator storage-${state.phase}`}
      role="status"
      title={
        state.phase === "ready"
          ? `SQLite · Esquema ${state.status.schemaVersion}`
          : message
      }
    >
      <Icon size={13} />
      <span>{message}</span>
    </span>
  );
}
