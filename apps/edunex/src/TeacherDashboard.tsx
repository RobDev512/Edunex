import { invoke } from "@tauri-apps/api/core";
import DesktopMenu from "./DesktopMenu";
import { useEffect, useMemo, useState } from "react";
import {
  Eye, LockKeyhole, MessageSquare, Presentation,
  Settings, PanelLeftClose, PanelLeftOpen, MonitorOff,
  LayoutGrid, List, Search, Users, Folder, Wifi,
  Check, X, Moon, Sun, Monitor, Info,
} from "lucide-react";

import "./App.css";

type Device = {
  id: string;
  name: string;
  group: string;
  online: boolean;
};

const actions = [
  { icon: LockKeyhole, label: "Bloquear" },
  { icon: MessageSquare, label: "Mensaje" },
  { icon: Presentation, label: "Presentar" },
];

function TeacherDashboard({ theme, toggleTheme, onBack }: { theme: "dark" | "light"; toggleTheme: () => void; onBack: () => void }) {
  const [sidebar, setSidebar] = useState(true);
  const [group, setGroup] = useState("Todos");
  const [status, setStatus] = useState("Todos");
  const [query, setQuery] = useState("");
  const [view, setView] = useState<"grid" | "list">("grid");

  const [selected, setSelected] = useState<string[]>([]);
  const [preview, setPreview] = useState<Device | null>(null);
  const [about, setAbout] = useState(false);

  const [devices, setDevices] = useState<Device[]>([]);
  const [notice, setNotice] = useState("Buscando equipos…");
  const [issue, setIssue] = useState("");
  useEffect(() => {
    let live = true;
    let timer: number | undefined;
    async function refresh() {
      try {
        const rows = await invoke<Device[]>("roster");
        if (!live) return;
        setDevices(rows);
        setSelected(ids => ids.filter(id => rows.some(row => row.id === id)));
        setPreview(old => rows.find(row => row.id === old?.id) ?? null);
        setNotice("Red local · " + new Date().toLocaleTimeString());
      } catch (error) {
        if (!live) return;
        setDevices([]);
        setSelected([]);
        setPreview(null);
        setNotice(String(error));
      }
      if (live) timer = window.setTimeout(refresh, 3200);
    }
    void refresh();
    return () => { live = false; window.clearTimeout(timer); };
  }, []);
  const [request, setRequest] = useState({id:"", text:""});
  async function invite(id:string) {
    try {
      const code = await invoke<string>("request_local",{id});
      setRequest({id,text:"Compara en el estudiante · " + code + " · Válido 90 s"});
    } catch(e) { setRequest({id,text:String(e)}); }
  }
  async function revoke(id: string) {
    try {
      await invoke("revoke_peer", { id });
      setPreview(null);
      setIssue("");
    } catch (e) { setIssue(String(e)); }
  }

  const filtered = useMemo(
    () => devices.filter(device =>
      (group === "Todos" || device.group === group) &&
      (status === "Todos" ||
        (device.group === "Vinculados" && device.online === (status === "En línea"))) &&
      device.name.toLowerCase().includes(query.toLowerCase())
    ),
    [devices, group, status, query],
  );

  const activeDevice = devices.find(
    device => selected.length === 1 && device.id === selected[0]
  );

  function toggleSelection(id: string) {
    setSelected(previous =>
      previous.includes(id)
        ? previous.filter(value => value !== id)
        : [...previous, id]
    );
  }

  function selectGroup(value: string) {
    setGroup(value);
    setSelected([]);
  }



  function renderScreen(device: Device) {
    return (
      <div className="device-screen screen-0">
        <div className="offline-screen">
          {device.online ? <Monitor size={28} /> : <MonitorOff size={28} />}
          <span>{device.online ? "En línea" : device.group === "Vinculados" ? "Sin conexión" : "Anuncio local"}</span>
        </div>
      </div>
    );
  }

  return (
    <main className="app" data-theme={theme}>
      <header className="brandbar">
        
        <span className="brand-context">Aula de informática</span>
        <span className="demo-tag">Laboratorio · Docente</span>
      </header>

      <DesktopMenu menus={[
        {
          title: "Archivo",
          items: [
            {
              label: "Cerrar sesión",
              action: onBack,
            },
          ],
        },
        {
          title: "Aula",
          items: [
            {
              label: "Seleccionar todos",
              action: () => setSelected(filtered.map(d => d.id)),
            },
            {
              label: "Deseleccionar todos",
              action: () => setSelected([]),
            },
            {
              label: "Restablecer filtros",
              action: () => {
                selectGroup("Todos");
                setStatus("Todos");
                setQuery("");
              },
            },
          ],
        },
        {
          title: "Ver",
          items: [
            {
              label: sidebar ? "Contraer panel" : "Expandir panel",
              action: () => setSidebar(!sidebar),
            },
            {
              label: "Cuadrícula",
              action: () => setView("grid"),
            },
            {
              label: "Lista",
              action: () => setView("list"),
            },
            {
              label: "Cambiar tema",
              action: toggleTheme,
            },
          ],
        },
        {
          title: "Herramientas",
          items: [
            {
              label: "Configuración de red",
              disabled: true,
            },
            {
              label: "Administración de cuentas",
              disabled: true,
            },
          ],
        },
        {
          title: "Ayuda",
          items: [
            {
              label: "Acerca de Edunex",
              action: () => setAbout(true),
            },
          ],
        },
      ]} />

      <section className="toolbar">
        <button
          className="tool"
          disabled={!activeDevice}
          onClick={() => activeDevice && setPreview(activeDevice)}
        >
          <Eye size={22} />
          <span>Detalles</span>
        </button>

        <div className="tool-divider" />

        {actions.map(({ icon: Icon, label }) => (
          <button
            key={label}
            className="tool"
            disabled
            title="Pendiente de integración con el backend"
          >
            <Icon size={22} />
            <span>{label}</span>
          </button>
        ))}

        <div className="toolbar-spacer" />

        <button className="tool" onClick={toggleTheme}>
          {theme === "dark" ? <Sun size={22} /> : <Moon size={22} />}
          <span>Apariencia</span>
        </button>

        <button className="tool" disabled>
          <Settings size={22} />
          <span>Ajustes</span>
        </button>
      </section>

      <div className="workspace">
        <aside className={`sidebar ${sidebar ? "" : "collapsed"}`}>
          <div className="sidebar-heading">
            {sidebar && <strong>Equipos</strong>}
            <button
              className="icon-button"
              aria-label={sidebar ? "Contraer panel" : "Expandir panel"}
              onClick={() => setSidebar(!sidebar)}
            >
              {sidebar ? <PanelLeftClose /> : <PanelLeftOpen />}
            </button>
          </div>

          {sidebar ? (
            <>
              <div className="section-label">Grupos</div>

              {["Todos", "Vinculados", "Sin verificar"].map(value => (
                <button
                  key={value}
                  className={`side-button ${group === value ? "active" : ""}`}
                  onClick={() => selectGroup(value)}
                >
                  {value === "Todos" ? <Users size={17} /> : <Folder size={17} />}
                  <span>{value}</span>
                  <small>
                    {value === "Todos" ? devices.length : devices.filter(d => d.group === value).length}
                  </small>
                </button>
              ))}

              <div className="section-label">Estado</div>

              {["Todos", "En línea", "Desconectados"].map(value => (
                <button
                  key={value}
                  className={`side-button ${status === value ? "active" : ""}`}
                  onClick={() => {
                    setStatus(value);
                    setSelected([]);
                  }}
                >
                  <i className={`status-dot ${
                    value === "En línea" ? "online" : ""
                  }`} />
                  <span>{value}</span>
                </button>
              ))}
            </>
          ) : (
            <>
              <button
                className={`icon-button ${group === "Todos" ? "active" : ""}`}
                title="Todos los equipos"
                aria-label="Todos los equipos"
                onClick={() => selectGroup("Todos")}
              >
                <Users size={20} />
              </button>

              {["Vinculados", "Sin verificar"].map(value => (
                <button
                  key={value}
                  className={`icon-button ${group === value ? "active" : ""}`}
                  title={value}
                  aria-label={value}
                  onClick={() => selectGroup(value)}
                >
                  <Folder size={17} />
                  <span className="collapsed-group-label">
                    {value[0]}
                  </span>
                </button>
              ))}
            </>
          )}
        </aside>

        <section className="content">
          <div className="content-heading">
            <div>
              <h1>Equipos del aula</h1>
              <p>{devices.filter(d => d.online).length} en línea · {devices.length} {devices.length === 1 ? "registro" : "registros"}</p>
            </div>

            <div className="view-controls">
              <label className="search">
                <Search size={17} />
                <input
                  aria-label="Buscar equipo"
                  placeholder="Buscar equipo..."
                  value={query}
                  onChange={event => {
                    setQuery(event.target.value);
                    setSelected([]);
                  }}
                />
              </label>

              <button
                className={`icon-button ${view === "grid" ? "active" : ""}`}
                aria-label="Vista de cuadrícula"
                onClick={() => setView("grid")}
              >
                <LayoutGrid size={20} />
              </button>

              <button
                className={`icon-button ${view === "list" ? "active" : ""}`}
                aria-label="Vista de lista"
                onClick={() => setView("list")}
              >
                <List size={20} />
              </button>
            </div>
          </div>

          <div className={view === "grid" ? "device-grid" : "device-list"}>
            {filtered.map(device => (
              <button
                className={`device-card ${
                  selected.includes(device.id) ? "selected" : ""
                }`}
                key={device.id}
                aria-pressed={selected.includes(device.id)}
                onClick={() => toggleSelection(device.id)}
                onDoubleClick={() => setPreview(device)}
              >
                {renderScreen(device)}
                <div className="device-info">
                  <i className={`status-dot ${device.online ? "online" : ""}`} />
                  <strong>{device.name}</strong>
                  <small>{device.group}</small>
                  {selected.includes(device.id) && <Check size={16} />}
                </div>
              </button>
            ))}
          </div>

          {filtered.length === 0 && (
            <div className="empty">
              <Monitor size={36} />
              <p>No se encontraron equipos.</p>
            </div>
          )}
        </section>
      </div>

      <footer className="statusbar">
        <Wifi size={15} />
        <span>{notice}</span>
        <span className="toolbar-spacer" />
        <span>{selected.length} seleccionados</span>
        <span>Edunex 0.1.0</span>
      </footer>

      {(preview || about) && (
        <div className="modal-backdrop" onClick={() => {
          setPreview(null);
          setAbout(false);
        }}>
          <section
            className="modal"
            role="dialog"
            aria-modal="true"
            aria-label={preview ? "Vista de equipo" : "Acerca de Edunex"}
            onClick={event => event.stopPropagation()}
          >
            <div className="modal-heading">
              <h2>{preview ? preview.name : "Edunex"}</h2>
              <button className="icon-button" aria-label="Cerrar"
                onClick={() => {
                  setPreview(null);
                  setAbout(false);
                }}
              ><X /></button>
            </div>

            {preview ? (
              <>
                {renderScreen(preview)}
                <p>{preview.group} · {preview.id}</p>
                {preview.group === "Sin verificar" && <div>
                  <button className="secondary-button" onClick={() => void invite(preview.id)}>Solicitar vínculo en esta PC</button>
                  {request.id === preview.id && <p role="status">{request.text}</p>}
                </div>}
                {preview.group === "Vinculados" && <details><summary>Revocar vínculo</summary>
                  <button className="secondary-button" onClick={() => void revoke(preview.id)}>Confirmar revocación</button>
                </details>}
                {issue && <p role="alert">{issue}</p>}
                <p>Sin captura de pantalla.</p>
              </>
            ) : (
              <div className="about">
                <Info size={30} />
                <h3>Edunex 0.1.0</h3>
                <p>Proyecto de administración de aulas de código abierto.</p>
                <p>Prototipo de interfaz · GNU GPL v3.0</p>
              </div>
            )}
          </section>
        </div>
      )}
    </main>
  );
}

export default TeacherDashboard;
