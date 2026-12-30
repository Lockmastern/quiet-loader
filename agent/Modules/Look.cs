using System.Collections.Generic;
using GorillaLocomotion;
using GorillaTag.Rendering;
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

        public override void Apply(float value) => Tint.SetGray(true);
        public override void Undo() => Tint.SetGray(false);
    }

    /// <summary>The game can tint the whole picture, which two modules use. A color wins over gray.</summary>
    static class Tint
    {
        static bool gray;
        static Color? color;

        public static void SetGray(bool on) { gray = on; Apply(); }
        public static void SetColor(Color? value) { color = value; Apply(); }

        static void Apply()
        {
            var lights = GameLightingManager.instance;
            if (lights != null) lights.SetDesaturateAndTintEnabled(gray || color.HasValue, color ?? Color.white);
        }
    }

    public sealed class ColorFilter : Module
    {
        public override string Id => "color_filter";
        public override string Name => "Color filter";
        public override string About => "Paints the whole world in one color";
        public override Category Category => Category.Visual;
        public override string Group => "Look";
        public override string[] Choices => new[] { "Sepia", "Night green", "Cold blue", "Warm red", "Slow rainbow" };
        static readonly Color[] Colors =
        {
            new Color(1f, 0.8f, 0.55f), new Color(0.35f, 1f, 0.4f), new Color(0.5f, 0.75f, 1f), new Color(1f, 0.5f, 0.4f),
        };

        public override void EveryFrame(float value)
        {
            int choice = Mathf.RoundToInt(value);
            Tint.SetColor(choice < Colors.Length ? Colors[choice] : Color.HSVToRGB(Time.unscaledTime / 20 % 1, 0.55f, 1));
        }

        public override void Undo() => Tint.SetColor(null);
    }

    public sealed class NameTags : Module
    {
        public override string Id => "name_tags";
        public override string Name => "Names above players";
        public override string About => "Large names that always face you. Hidden by walls";
        public override Category Category => Category.Visual;
        public override string Group => "Players";
        readonly Draw.Labels labels = new Draw.Labels(false);

        public override void EveryFrame(float value)
        {
            var camera = Draw.View();
            if (camera == null) return;
            labels.Begin();
            foreach (var rig in Draw.OtherPlayers())
            {
                string name = rig.Creator?.SanitizedNickName ?? "";
                bool friend = Features.Friends.Is(rig, out string nickname);
                // The game's font has no star.
                if (friend) name = "* " + (nickname == "" ? name : $"{nickname} ({name})");
                var color = rig.setMatIndex > 0 ? Draw.Tagged : friend ? Features.Friends.Color : Color.white;
                labels.Add(rig, name + NameDetails.Of(rig), 0.65f, color, camera.transform);
            }
            labels.End();
        }

        public override void Undo() => labels.Clear();
    }

    public sealed class NameDetails : Module
    {
        public override string Id => "name_details";
        public override string Name => "Name details";
        public override string About => "Adds distance, platform and color code to Names above players";
        public override Category Category => Category.Visual;
        public override string Group => "Players";
        static readonly Dictionary<VRRig, string> texts = new Dictionary<VRRig, string>();

        public static string Of(VRRig rig) => texts.TryGetValue(rig, out var text) ? text : "";

        public override void Apply(float value)
        {
            texts.Clear();
            var (player, network) = (GTPlayer.Instance, NetworkSystem.Instance);
            if (player == null || network == null) return;
            // Like the distance on ESP.
            bool distance = Features.ModuleHost.RestrictedAllowed();
            foreach (var rig in Draw.OtherPlayers())
            {
                // The three numbers from the color screen on the in-game computer.
                int Digit(float part) => Mathf.RoundToInt(part * 9);
                var parts = new List<string> { $"{Digit(rig.playerColor.r)} {Digit(rig.playerColor.g)} {Digit(rig.playerColor.b)}" };
                string platform = rig.Creator == null ? null : network.GetPlayerPlatform(rig.Creator);
                if (!string.IsNullOrEmpty(platform)) parts.Insert(0, platform == "PC" ? "Meta PC" : platform);
                if (distance) parts.Insert(0, $"{Vector3.Distance(player.headCollider.transform.position, rig.transform.position):0} m");
                texts[rig] = "\n" + string.Join("  ", parts);
            }
        }

        public override void Undo() => texts.Clear();
    }

    /// <summary>Leaves out other players' items. They still wear them for everyone else.</summary>
    public sealed class HideCosmetics : Module
    {
        public override string Id => "hide_cosmetics";
        public override string Name => "Hide cosmetics";
        public override string About => "Other players without their hats and items";
        public override Category Category => Category.Visual;
        public override string Group => "Players";
        readonly List<Renderer> hidden = new List<Renderer>();

        public override void Apply(float value)
        {
            hidden.RemoveAll(r => r == null);
            foreach (var rig in Draw.OtherPlayers())
            {
                if (rig.mergedSet?.items == null || rig.cosmeticsObjectRegistry == null) continue;
                foreach (var item in rig.mergedSet.items)
                {
                    if (item.isNullItem || !rig.cosmeticsObjectRegistry.TryGetLoaded(item.displayName, out var parts)) continue;
                    foreach (var renderer in parts.allRenderers)
                    {
                        if (renderer == null || renderer.forceRenderingOff) continue;
                        renderer.forceRenderingOff = true;
                        hidden.Add(renderer);
                    }
                }
            }
        }

        public override void Undo()
        {
            foreach (var renderer in hidden)
                if (renderer != null) renderer.forceRenderingOff = false;
            hidden.Clear();
        }
    }
}
