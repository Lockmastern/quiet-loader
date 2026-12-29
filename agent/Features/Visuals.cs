using System.Collections.Generic;
using Newtonsoft.Json.Linq;
using UnityEngine;
using UnityEngine.Rendering;
using UnityEngine.Rendering.Universal;
using UnityEngine.XR;

namespace QuietAgent.Features
{
    /// <summary>Frame rate cap, render scale and quality level.</summary>
    public sealed class Visuals : Feature
    {
        public override string Id => "visuals";

        int? cap, quality;
        float? scale;
        int originalCap, originalVSync, originalQuality;
        float originalEyeScale;
        // A quality change can switch pipeline assets, so each one's own value is kept.
        readonly Dictionary<UniversalRenderPipelineAsset, float> originalScales =
            new Dictionary<UniversalRenderPipelineAsset, float>();

        public override bool Handle(string command, JObject args)
        {
            switch (command)
            {
                case "set_fps_cap": SetCap(Optional<int>(args, "value")); return true;
                case "set_render_scale": SetScale(Optional<float>(args, "value")); return true;
                case "set_quality": SetQuality(Optional<int>(args, "value")); return true;
                default: return false;
            }
        }

        void SetCap(int? value)
        {
            if (value.HasValue && !cap.HasValue)
            {
                originalCap = Application.targetFrameRate;
                originalVSync = QualitySettings.vSyncCount;
            }
            else if (!value.HasValue && cap.HasValue)
            {
                Application.targetFrameRate = originalCap;
                QualitySettings.vSyncCount = originalVSync;
            }
            cap = value.HasValue ? Mathf.Clamp(value.Value, 30, 500) : (int?)null;
            Tick();
        }

        void SetScale(float? value)
        {
            if (value.HasValue && !scale.HasValue) originalEyeScale = XRSettings.eyeTextureResolutionScale;
            else if (!value.HasValue && scale.HasValue) RestoreScale();
            scale = value.HasValue ? Mathf.Clamp(value.Value, 0.5f, 2f) : (float?)null;
            Tick();
        }

        void RestoreScale()
        {
            foreach (var pair in originalScales)
                if (pair.Key != null) pair.Key.renderScale = pair.Value;
            originalScales.Clear();
            if (XRSettings.isDeviceActive) XRSettings.eyeTextureResolutionScale = originalEyeScale;
        }

        void SetQuality(int? value)
        {
            if (value.HasValue && (value < 0 || value >= QualitySettings.names.Length))
                throw new UserError("That quality level does not exist");
            if (value.HasValue && !quality.HasValue) originalQuality = QualitySettings.GetQualityLevel();
            if (value.HasValue) QualitySettings.SetQualityLevel(value.Value, true);
            else if (quality.HasValue) QualitySettings.SetQualityLevel(originalQuality, true);
            quality = value;
            Tick();
        }

        // The game sets some of these itself, for example on scene changes.
        public override void Tick()
        {
            if (cap.HasValue)
            {
                if (QualitySettings.vSyncCount != 0) QualitySettings.vSyncCount = 0;
                if (Application.targetFrameRate != cap.Value) Application.targetFrameRate = cap.Value;
            }
            if (!scale.HasValue) return;
            if (XRSettings.isDeviceActive)
            {
                // In VR this alone sets the resolution; changing both would multiply them.
                if (!Mathf.Approximately(XRSettings.eyeTextureResolutionScale, scale.Value))
                    XRSettings.eyeTextureResolutionScale = scale.Value;
            }
            else if (GraphicsSettings.currentRenderPipeline is UniversalRenderPipelineAsset asset)
            {
                if (!originalScales.ContainsKey(asset)) originalScales[asset] = asset.renderScale;
                if (!Mathf.Approximately(asset.renderScale, scale.Value)) asset.renderScale = scale.Value;
            }
        }

        public override void Report(JObject state)
        {
            state["fps_cap"] = cap;
            state["render_scale"] = scale;
            state["quality"] = quality;
            state["quality_levels"] = new JArray(QualitySettings.names);
        }

        public override void Restore()
        {
            SetScale(null);
            SetQuality(null);
            SetCap(null);
        }
    }
}
