import { useMemo, useState } from "react";
import { HeroBanner } from "./components/HeroBanner";
import { ProfileBar } from "./components/ProfileBar";
import { VramBar } from "./components/VramBar";
import { SettingsTabs } from "./components/SettingsTabs";
import { PRESET_ARTWORK_MAP, SCARLETT_ARTWORKS } from "./data/artworks";
import {
  SCARLETT_PRESETS,
  estimateVram,
  parseIniToConfig,
  serializeConfigToIni,
} from "./data/presets";
import { ScarlettConfig } from "./types/config";

export function App() {
  const [activePresetId, setActivePresetId] = useState(SCARLETT_PRESETS[0].id);
  const [artworkIndex, setArtworkIndex] = useState(
    PRESET_ARTWORK_MAP[SCARLETT_PRESETS[0].id] ?? 0
  );
  const [config, setConfig] = useState<ScarlettConfig>(
    SCARLETT_PRESETS[0].config
  );
  const [customLabel, setCustomLabel] = useState<string | null>(null);
  const [launchNotice, setLaunchNotice] = useState<string | null>(null);

  const activePreset = useMemo(
    () => SCARLETT_PRESETS.find((p) => p.id === activePresetId),
    [activePresetId]
  );

  const vramEstimate = useMemo(() => estimateVram(config, 12), [config]);
  const ambientArt = SCARLETT_ARTWORKS[artworkIndex] ?? SCARLETT_ARTWORKS[0];

  const handleSelectPreset = (id: string) => {
    const found = SCARLETT_PRESETS.find((p) => p.id === id);
    if (!found) return;
    setActivePresetId(found.id);
    setArtworkIndex(PRESET_ARTWORK_MAP[found.id] ?? 0);
    setConfig({ ...found.config });
    setCustomLabel(null);
    setLaunchNotice(null);
  };

  const handleChange = <K extends keyof ScarlettConfig>(
    key: K,
    value: ScarlettConfig[K]
  ) => {
    setConfig((prev) => ({ ...prev, [key]: value }));
    if (!customLabel) {
      setCustomLabel(`${activePreset?.name ?? "Preset"} (Modified)`);
    }
  };

  const handleImportIni = (iniText: string, fileName: string) => {
    const parsed = parseIniToConfig(iniText, config);
    setConfig(parsed);
    setActivePresetId("custom");
    setCustomLabel(`Imported: ${fileName}`);
    setLaunchNotice(`Loaded settings from ${fileName}`);
  };

  const handleExportIni = () => {
    const content = serializeConfigToIni(config);
    const blob = new Blob([content], { type: "text/plain;charset=utf-8" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = "scarlett-preset.ini";
    a.click();
    URL.revokeObjectURL(url);
  };

  const handleLaunch = async () => {
    if ("__TAURI_INTERNALS__" in window) {
      try {
        const { invoke } = await import("@tauri-apps/api/core");
        const msg = await invoke<string>("launch_scarlett", {
          iniContent: serializeConfigToIni(config),
        });
        setLaunchNotice(msg);
        return;
      } catch (err) {
        setLaunchNotice(`Launch error: ${String(err)}`);
        return;
      }
    }
    setLaunchNotice(
      "Browser preview mode — build with Tauri + Rust toolchain to launch scarlett.exe"
    );
  };

  const activeName =
    customLabel ?? activePreset?.name ?? "Custom Scarlett Profile";

  return (
    <div className="relative min-h-screen overflow-x-hidden bg-[#0b0714]">
      {/* Fixed ambient Vice sunset backdrop so frosted-glass panels stay vibrant */}
      <div className="pointer-events-none fixed inset-0 z-0 overflow-hidden">
        {ambientArt && (
          <img
            src={ambientArt.src}
            alt=""
            aria-hidden="true"
            className="h-full w-full scale-105 object-cover object-center opacity-30 blur-md transition-all duration-700"
          />
        )}
        <div
          className="absolute inset-0"
          style={{
            background:
              "radial-gradient(circle at 18% 12%, rgba(255, 77, 141, 0.24), transparent 45%), radial-gradient(circle at 86% 18%, rgba(46, 230, 214, 0.16), transparent 42%), radial-gradient(circle at 50% 95%, rgba(123, 63, 228, 0.22), transparent 50%), linear-gradient(180deg, rgba(11, 7, 20, 0.65) 0%, rgba(11, 7, 20, 0.90) 100%)",
          }}
        />
      </div>

      <main className="relative z-10 mx-auto flex min-h-screen max-w-6xl flex-col gap-4 px-4 py-6 md:px-6">
        <HeroBanner
          activePresetName={activeName}
          config={config}
          artworks={SCARLETT_ARTWORKS}
          artworkIndex={artworkIndex}
          onSelectArtwork={setArtworkIndex}
          onLaunch={handleLaunch}
          launchNotice={launchNotice}
        />
        <ProfileBar
          presets={SCARLETT_PRESETS}
          activePresetId={activePresetId}
          onSelectPreset={handleSelectPreset}
          onImportIni={handleImportIni}
          onExportIni={handleExportIni}
        />
        <VramBar estimate={vramEstimate} />
        <SettingsTabs config={config} onChange={handleChange} />
      </main>
    </div>
  );
}

export default App;
