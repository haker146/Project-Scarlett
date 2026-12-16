export type UpscalerKind = "dlss-rr" | "dlss" | "fsr" | "xess" | "off";
export type UpscalerMode =
  | "native"
  | "ultra quality"
  | "quality"
  | "balanced"
  | "performance";
export type FrameGeneratorKind = "dlss" | "fsr" | "xess" | "off";
export type QualityTier = "low" | "medium" | "high" | "ultra" | "default";
export type ToggleState = "on" | "off" | "default";
export type ReflexMode = "off" | "on" | "boost";
export type TelemetryHudMode = "off" | "small" | "medium";

export interface ScarlettConfig {
  // Display & Upscaling
  resolution: string;
  frame_rate: string;
  desired_fps: string;
  upscaler: UpscalerKind;
  upscaler_mode: UpscalerMode;
  rr_mode: string;
  dlss_preset: string;
  frame_generator: FrameGeneratorKind;
  frame_generation: string;
  reflex: ReflexMode;
  frame_warp: boolean;
  hdr: boolean;
  motion_blur: ToggleState;

  // Visual Fidelity
  bvh_quality: QualityTier;
  global_illumination_quality: QualityTier;
  reflection_quality: QualityTier;
  mirror_quality: QualityTier;
  rt_directional_shadows: QualityTier;
  rt_local_shadows: QualityTier;
  rt_dynamic_shadows: ToggleState;
  directional_shadow_quality: QualityTier;
  local_shadow_quality: QualityTier;
  shadow_soft_shadows: QualityTier;
  texture_quality: QualityTier;
  texture_streaming_quality: QualityTier;
  lighting_quality: QualityTier;
  particle_quality: QualityTier;
  volumetrics_quality: QualityTier;
  water_quality: QualityTier;
  vrs_enabled: ToggleState;
  aniso_16: boolean;
  async_compute_enabled: ToggleState;
  lod_scale: string;

  // Controls & Input
  prompts: "auto" | "xbox" | "playstation" | "keyboard";
  mixed_input: boolean;
  native_aim: boolean;
  ds_triggers: "auto" | "on" | "off";
  ds_haptics: "auto" | "on" | "off";
  first_person: ToggleState;

  // Diagnostics & Runtimes
  hud_mode: TelemetryHudMode;
  json_benchmark_export: boolean;
  release_idle_dlss_sr: boolean;
  dx_cache_warm_map: boolean;
  cpu_cores_mode: "free" | "tiers";
}

export interface ScarlettPreset {
  id: string;
  name: string;
  subtitle: string;
  badge: string;
  consoleProfile: "x" | "s";
  config: ScarlettConfig;
}

export interface VramEstimate {
  baseGb: number;
  texturesGb: number;
  rayTracingGb: number;
  upscalerGb: number;
  totalGb: number;
  budgetGb: number;
}
