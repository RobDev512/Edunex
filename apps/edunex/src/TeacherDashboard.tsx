import DesktopMenu from "./DesktopMenu";
import { useMemo, useState } from "react";
import {
  Eye, LockKeyhole, MessageSquare, Presentation,
  Settings, PanelLeftClose, PanelLeftOpen, MonitorOff,
  LayoutGrid, List, Search, Users, Folder, Wifi,
  Check, X, Moon, Sun, Monitor, Info,
} from "lucide-react";

import "./App.css";

type Device = {
  id: number;
  name: string;
  group: string;
  online: boolean;
};

const devices: Device[] = Array.from(
  { length: 12 },
  (_, index) => ({
    id: index + 1,
    name: `PC-${String(index + 1).padStart(2, "0")}`,
    group: index < 6 ? "Grupo A" : "Grupo B",
    online: index !== 5 && index !== 11,
  }),
);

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

  const [selected, setSelected] = useState<number[]>([]);
  const [preview, setPreview] = useState<Device | null>(null);
  const [about, setAbout] = useState(false);

  const filtered = useMemo(
    () => devices.filter(device =>
      (group === "Todos" || device.group === group) &&
      (status === "Todos" ||
        device.online === (status === "En línea")) &&
      device.name.toLowerCase().includes(query.toLowerCase())
    ),
    [group, status, query],
  );

  const activeDevice = devices.find(
    device => selected.length === 1 && device.id === selected[0]
  );

  function toggleSelection(id: number) {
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
      <div className={`device-screen screen-${device.id % 3}`}>
        {device.online ? (
          <div className="simulated-window">
            <div className="simulated-title">
              <span /><span /><span />
            </div>
            <div className="simulated-content">
              <div className="simulated-sidebar" />
              <div className="simulated-lines">
                <div /><div /><div /><div /><div />
              </div>
            </div>
          </div>
        ) : (
          <div className="offline-screen">
            <MonitorOff size={28} />
            <span>Sin conexión</span>
          </div>
        )}
      </div>
    );
  }

  return (
    <main className="app" data-theme={theme}>
      <header className="brandbar">
        
        <span className="brand-context">Aula de informática</span>
        <span className="demo-tag">Vista previa · Docente</span>
      </header>

      <DesktopMenu menus={[
        {
          title: "Archivo",
          items: [
            {
              label: "Volver a selección de modo",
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
          disabled={!activeDevice?.online}
          onClick={() => activeDevice && setPreview(activeDevice)}
        >
          <Eye size={22} />
          <span>Ver pantalla</span>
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

              {["Todos", "Grupo A", "Grupo B"].map(value => (
                <button
                  key={value}
                  className={`side-button ${group === value ? "active" : ""}`}
                  onClick={() => selectGroup(value)}
                >
                  {value === "Todos" ? <Users size={17} /> : <Folder size={17} />}
                  <span>{value}</span>
                  <small>
                    {value === "Todos" ? devices.length : 6}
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

              {["Grupo A", "Grupo B"].map(value => (
                <button
                  key={value}
                  className={`icon-button ${group === value ? "active" : ""}`}
                  title={value}
                  aria-label={value}
                  onClick={() => selectGroup(value)}
                >
                  <Folder size={17} />
                  <span className="collapsed-group-label">
                    {value.slice(-1)}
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
              <p>10 conectados de 12 equipos · Datos simulados</p>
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
                onDoubleClick={() => device.online && setPreview(device)}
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
        <span>Modo de demostración · Sin conexión real</span>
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
                <p>Vista individual simulada. No se está capturando una pantalla real.</p>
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
