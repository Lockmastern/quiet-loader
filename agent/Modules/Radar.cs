using System.Collections.Generic;
using System.Linq;
using GorillaLocomotion;
using UnityEngine;

namespace QuietAgent.Modules
{
    public sealed class Radar : EspModule
    {
        const float Radius = 0.13f;

        public override string Id => "radar";
        public override string Name => "Radar";
        public override string About => "A round map in the corner of your view. Up is where you look";
        public override float Min => 5;
        public override float Max => 60;
        public override float Step => 5;
        public override float Default => 25;
        public override string Suffix => " m";
        static bool shown;
        readonly Sprites back = new Sprites(3940, Draw.Disc()), dots = new Sprites(3941, Draw.Disc());

        /// <summary>How much room it takes at the lower right.</summary>
        public static float CornerHeight(Camera camera) => shown ? Radius * 2 + 0.03f : 0;

        public override void EveryFrame(float value)
        {
            var (camera, player) = (Draw.View(), GTPlayer.Instance);
            if (camera == null || player == null) return;
            shown = true;
            var middle = Sprites.Corner(camera, 1, -1) + new Vector2(-Radius, Radius);
            back.Begin();
            dots.Begin();
            back.Add(camera, new Color(0.75f, 0.8f, 0.85f, 0.5f), middle, Vector2.one * (Radius * 2 + 0.01f));
            back.Add(camera, new Color(0.05f, 0.07f, 0.09f, 0.85f), middle, Vector2.one * Radius * 2);
            var head = player.headCollider.transform;
            var turn = Quaternion.Euler(0, -head.eulerAngles.y, 0);
            foreach (var rig in Draw.OtherPlayers())
            {
                var way = turn * (rig.transform.position - head.position);
                // Players beyond the range stay at the edge, smaller.
                var place = Vector2.ClampMagnitude(new Vector2(way.x, way.z) / value, 0.92f);
                bool far = new Vector2(way.x, way.z).magnitude > value;
                dots.Add(camera, ColorOf(rig), middle + place * Radius, Vector2.one * (far ? 0.012f : 0.022f));
            }
            dots.Add(camera, Color.white, middle, Vector2.one * 0.016f);
            back.End();
            dots.End();
        }

        public override void Undo()
        {
            shown = false;
            back.Clear();
            dots.Clear();
        }
    }

    public sealed class EspColors : EspModule
    {
        public override string Id => "esp_colors";
        public override string Name => "ESP colors";
        public override string About => "For ESP, distance, lines, trails and the radar";
        public override string[] Choices => new[] { "Player's own color", "By distance" };

        public override void Apply(float value) => Colors = Mathf.RoundToInt(value) == 0 ? Scheme.Own : Scheme.Distance;
        public override void Undo() => Colors = Scheme.Tagged;
    }

    public sealed class PlayerTrails : EspModule
    {
        const float Interval = 0.15f;

        public override string Id => "player_trails";
        public override string Name => "Player trails";
        public override string About => "Where each player just went, through walls";
        public override float Min => 1;
        public override float Max => 15;
        public override float Default => 5;
        public override string Suffix => " s";
        readonly Dictionary<VRRig, List<(float At, Vector3 Place)>> paths = new Dictionary<VRRig, List<(float, Vector3)>>();
        readonly Draw.Lines lines = new Draw.Lines();
        float next;

        public override void EveryFrame(float value)
        {
            var here = Draw.OtherPlayers().ToList();
            // Rigs are used again for other players.
            foreach (var gone in paths.Keys.Where(r => !here.Contains(r)).ToList()) paths.Remove(gone);
            bool step = Time.time >= next;
            if (step) next = Time.time + Interval;
            lines.Begin();
            foreach (var rig in here)
            {
                if (!paths.TryGetValue(rig, out var path)) paths[rig] = path = new List<(float, Vector3)>();
                var place = rig.transform.position;
                if (step)
                {
                    path.RemoveAll(p => p.At < Time.time - value);
                    if (path.Count > 0 && Vector3.Distance(path[path.Count - 1].Place, place) > 12) path.Clear();
                    if (path.Count == 0 || Vector3.Distance(path[path.Count - 1].Place, place) > 0.05f) path.Add((Time.time, place));
                }
                if (path.Count > 0) lines.Add(ColorOf(rig), 0.03f, false, path.Select(p => p.Place).Append(place).ToArray());
            }
            lines.End();
        }

        public override void Undo()
        {
            paths.Clear();
            lines.Clear();
        }
    }
}
