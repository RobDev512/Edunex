import { useEffect, useState } from "react";
import {
  Presentation, Monitor, ArrowRight, ArrowLeft,
  ShieldCheck, WifiOff, EyeOff, Settings2,
} from "lucide-react";

import TeacherDashboard from "./TeacherDashboard";
import StorageIndicator from "./components/StorageIndicator";
import { useStorageStatus } from "./hooks/useStorageStatus";
import logo from "./assets/edunex.svg";
import "./App.css";

type Mode = "teacher" | "student" | null;
type Theme = "dark" | "light";
type Preference = Theme | "system";

function App() {
  const storageState = useStorageStatus();
  const [mode, setMode] = useState<Mode>(null);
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

  if (mode === "teacher") {
    return (
      <TeacherDashboard
        theme={theme}
        toggleTheme={toggleTheme}
        onBack={() => setMode(null)}
      />
    );
  }

  if (mode === "student") {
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

            <button
              className="secondary-button"
              onClick={() => setMode(null)}
            >
              <ArrowLeft size={16} />
              Volver a la selección de modo
            </button>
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

          <p className="page-description">
            Selecciona cómo deseas utilizar la aplicación.
          </p>

          <div className="mode-grid">
            <button
              className="mode-card"
              onClick={() => setMode("teacher")}
            >
              <div className="mode-symbol teacher-symbol">
                <Presentation size={30} />
              </div>

              <h2>Docente</h2>

              <p>
                Visualiza equipos y administra las actividades
                del aula.
              </p>

              <div className="mode-link">
                Continuar como docente <ArrowRight size={17} />
              </div>
            </button>

            <button
              className="mode-card"
              onClick={() => setMode("student")}
            >
              <div className="mode-symbol student-symbol">
                <Monitor size={30} />
              </div>

              <h2>Estudiante</h2>

              <p>
                Conecta este equipo al aula y participa
                en las actividades.
              </p>

              <div className="mode-link">
                Continuar como estudiante <ArrowRight size={17} />
              </div>
            </button>
          </div>

          <p className="preview-notice">
            Vista previa de desarrollo.
            La selección no concede permisos reales.
          </p>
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
