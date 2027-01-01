import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

export default function Presence() {
  const [code, setCode] = useState<string | null>(null);
  const [busy, setBusy] = useState(true);
  const [error, setError] = useState("");
  async function change(enabled: boolean | null) {
    setBusy(true);
    try {
      setCode(await invoke<string | null>("presence", { enabled }));
      setError("");
    } catch (e) { setError(String(e)); }
    finally { setBusy(false); }
  }
  useEffect(() => { void change(null); }, []);
  return <div className="student-status"><div>
    <strong>{code ? "Anuncio local · " + code : "Visibilidad local desactivada"}</strong>
    <p>Se anuncia un identificador temporal en la red. Esto no autoriza acceso.</p>
    <button disabled={busy} className="secondary-button" onClick={() => void change(!code)}>
      {code ? "Dejar de anunciar" : "Anunciar este equipo"}
    </button>
    {error && <p role="alert">{error}</p>}
  </div></div>;
}
