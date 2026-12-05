import { api } from "../api";
import icono from "../assets/icono.png";
import type { AppInfo } from "../types";
import { SettingRow, SettingsSection } from "./settings/SettingRow";

/** Acerca de: versión, carpetas, atajos y créditos (D46). */
export function AboutView({ info }: { info: AppInfo | null }) {
  return (
    <section className="panel scroll about">
      <div className="about-header">
        <img src={icono} alt="" width={56} height={56} />
        <div>
          <h2>meeting-notes</h2>
          <p className="help">Transcribe tus reuniones en local y genera las notas con IA.</p>
        </div>
      </div>

      <SettingsSection title="Acerca de">
        <SettingRow label="Versión">
          <code>{info ? `v${info.version}` : "…"}</code>
        </SettingRow>
        <SettingRow label="Reuniones" info="Una carpeta por reunión, con el audio, la transcripción y las notas.">
          <span className="path" title={info?.meetingsDir}>
            {info?.meetingsDir ?? "…"}
          </span>
          <button onClick={() => api.openMeetingsFolder()}>Abrir</button>
        </SettingRow>
        <SettingRow label="Registros" info="Los logs de la app. Si algo falla, adjúntalos al avisar.">
          <span className="path" title={info?.logsDir}>
            {info?.logsDir ?? "…"}
          </span>
          <button onClick={() => api.openLogsFolder()}>Abrir</button>
        </SettingRow>
      </SettingsSection>

      <SettingsSection title="Atajos">
        <SettingRow label="Empezar o parar la grabación">
          <kbd>{info?.recordShortcut ?? "…"}</kbd>
        </SettingRow>
        <SettingRow label="Mostrar u ocultar esta ventana">
          <kbd>{info?.toggleShortcut ?? "…"}</kbd>
        </SettingRow>
      </SettingsSection>

      <SettingsSection title="Créditos">
        <div className="credits">
          <p>
            <strong>Parakeet TDT v3</strong> de NVIDIA, convertido a ONNX por istupakov. <strong>Silero VAD</strong>.
            Modelos de voces de <strong>pyannote</strong> y <strong>WeSpeaker</strong>. Cancelación de eco con{" "}
            <strong>sonora</strong> (WebRTC). Iconos de <strong>Lucide</strong>.
          </p>
          <p>
            Hecho con Tauri, Rust y React. Meetily y Handy sirvieron de referencia. Licencia MIT.
          </p>
        </div>
      </SettingsSection>
    </section>
  );
}
