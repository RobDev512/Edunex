import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

export default function Presence() {
  const [code, setCode] = useState<string | null>(null);
  const [link, setLink] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [actionError, setActionError] = useState("");
  const active = useRef(false);
  async function update(enabled: boolean | null, answer: string | null, manual = true) {
    if (active.current) return;
    active.current = true;
    if (manual) { setBusy(true); setActionError(""); }
    try {
      const current = await invoke<string | null>("presence", { enabled });
      const state = await invoke<string>("student_link", { answer });
      setCode(current);
      setLink(state);
      setError("");
    } catch(e) {
      if (manual) setActionError(String(e));
      setError(String(e));
      setLink("");
    } finally {
      active.current = false;
      if (manual) setBusy(false);
    }
  }
  useEffect(() => {
    void update(null,null,false);
    const timer = window.setInterval(() => void update(null,null,false),1500);
    return () => window.clearInterval(timer);
  }, []);
  const pending = /^[a-f0-9]{32}$/.test(link);
  return <div className="student-status"><div>
    <strong role="status">{error ? "Estado no disponible" : pending ? "Solicitud docente · " + link.slice(0,8) :
      link || (code ? "Anuncio local · "+code : "Sin conexión")}</strong>
    {pending ? <>
      <p>Acepta solo si el código coincide con el del docente en esta PC. El vínculo se conservará.</p>
      <button disabled={busy} className="secondary-button" onClick={() => void update(null,link)}>Aceptar vínculo</button>{" "}
      <button disabled={busy} className="secondary-button" onClick={() => void update(null,"reject")}>Rechazar</button>
    </> : link ? <p>{link === "Revocado" ? "El docente retiró el vínculo." : "Prueba local de conexión · Sin compartir pantalla."}</p> :
    !error && <>
      <p>El anuncio temporal en la red no concede acceso.</p>
      <button disabled={busy} className="secondary-button" onClick={() => void update(!code,null)}>
        {code ? "Dejar de anunciar" : "Anunciar este equipo"}
      </button>
    </>}
    {(actionError || error) && <p role="alert">{actionError || error}</p>}
  </div></div>;
}
