import { useMemo, useState } from "react";
import { HeroBanner } from "./components/HeroBanner";
import { ProfileBar } from "./components/ProfileBar";
import { VramBar } from "./components/VramBar";
import { SettingsTabs } from "./components/SettingsTabs";
import {
  SCARLETT_PRESETS,
  estimateVram,
  parseIniToConfig,
  serializeConfigToIni,
} from "./data/presets";
import { ScarlettConfig } from "./types/config";

export function App() {
  const [activePresetId, setActivePresetId] = useState(SCARLETT_PRESETS[0].id);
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

  const handleSelectPreset = (id: string) => {
    const found = SCARLETT_PRESETS.find((p) => p.id === id);
    if (!found) return;
    setActivePresetId(found.id);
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
    // When running inside Tauri desktop shell, invoke the Rust backend command.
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
    <main className="mx-auto flex min-h-screen max-w-6xl flex-col gap-4 px-4 py-6 md:px-6">
      <HeroBanner
        activePresetName={activeName}
        config={config}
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
  );
}

export default App;
