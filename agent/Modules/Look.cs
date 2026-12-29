using System.Collections.Generic;
using GorillaTag.Rendering;
using TMPro;
using UnityEngine;

namespace QuietAgent.Modules
{
    public sealed class NoFog : Module
    {
        public override string Id => "no_fog";
        public override string Name => "No fog";
        public override string About => "Removes the haze near the ground and far away";
        public override Category Category => Category.Visual;
        public override string Group => "Look";
        static readonly int Height = Shader.PropertyToID("_ZoneGroundFogHeight");

        // The game sets the height again in each area.
        public override void Apply(float value) => Shader.SetGlobalFloat(Height, -9999);

        public override void Undo()
        {
            if (ZoneShaderSettings.hasActiveInstance) ZoneShaderSettings.activeInstance.BecomeActiveInstance(true);
        }
    }

    public sealed class NoParticles : Module
    {
        public override string Id => "no_particles";
        public override string Name => "No particles";
        public override string About => "Hides snow, rain, falling leaves and sparks";
        public override Category Category => Category.Visual;
        public override string Group => "Look";
        readonly List<ParticleSystemRenderer> hidden = new List<ParticleSystemRenderer>();
        float next;

        public override void Apply(float value)
        {
            // Searching everything takes a moment, and new particles only appear with a new area.
            if (Time.unscaledTime < next) return;
            next = Time.unscaledTime + 2;
            hidden.RemoveAll(r => r == null);
            foreach (var renderer in Object.FindObjectsByType<ParticleSystemRenderer>(FindObjectsSortMode.None))
            {
                if (renderer.forceRenderingOff) continue;
                renderer.forceRenderingOff = true;
                hidden.Add(renderer);
            }
        }

        public override void Undo()
        {
            foreach (var renderer in hidden)
                if (renderer != null) renderer.forceRenderingOff = false;
            hidden.Clear();
            next = 0;
        }
    }

    public sealed class BlackAndWhite : Module
    {
        public override string Id => "black_white";
        public override string Name => "Black and white";
        public override string About => "Takes the color out of the world";
        public override Category Category => Category.Visual;
        public override string Group => "Look";

        public override void Apply(float value) => Set(true);
        public override void Undo() => Set(false);

        static void Set(bool on)
        {
            if (GameLightingManager.instance != null) GameLightingManager.instance.SetDesaturateAndTintEnabled(on, Color.white);
        }
    }

    public sealed class NameTags : Module
    {
        public override string Id => "name_tags";
        public override string Name => "Names above players";
        public override string About => "Large names that always face you. Hidden by walls";
        public override Category Category => Category.Visual;
        public override string Group => "Players";
        readonly Dictionary<VRRig, TextMeshPro> tags = new Dictionary<VRRig, TextMeshPro>();
        readonly HashSet<VRRig> seen = new HashSet<VRRig>();

        public override void EveryFrame(float value)
        {
            var camera = Camera.main;
            if (camera == null) return;
            seen.Clear();
            foreach (var rig in Draw.OtherPlayers())
            {
                seen.Add(rig);
                Show(rig, rig.Creator.SanitizedNickName ?? "", camera.transform);
            }
            foreach (var pair in tags)
                if (pair.Value != null) pair.Value.enabled = pair.Key != null && seen.Contains(pair.Key);
        }

        internal void Show(VRRig rig, string name, Transform camera)
        {
            if (!tags.TryGetValue(rig, out var text) || text == null)
            {
                var host = new GameObject("QuietName");
                Object.DontDestroyOnLoad(host);
                tags[rig] = text = host.AddComponent<TextMeshPro>();
                if (rig.playerText1 != null) text.font = rig.playerText1.font;
                text.alignment = TextAlignmentOptions.Center;
                text.fontSize = 1.2f;
            }
            text.enabled = true;
            if (text.text != name) text.text = name;
            text.color = rig.setMatIndex > 0 ? Draw.Tagged : Color.white;
            text.transform.localScale = Vector3.one * rig.scaleFactor;
            text.transform.position = rig.transform.position + Vector3.up * 0.65f * rig.scaleFactor;
            text.transform.rotation = Quaternion.LookRotation(text.transform.position - camera.position);
        }

        public override void Undo()
        {
            foreach (var text in tags.Values)
                if (text != null) Object.Destroy(text.gameObject);
            tags.Clear();
        }
    }
}
