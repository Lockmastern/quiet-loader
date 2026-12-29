using System.Linq;
using GorillaLocomotion;
using UnityEngine;

namespace QuietAgent.Modules
{
    public abstract class AdvantageModule : Module
    {
        public override Category Category => Category.Advantage;

        protected static bool Tagged(VRRig rig) => rig.setMatIndex > 0;
        protected static bool MeTagged => GorillaTagger.Instance != null && Tagged(GorillaTagger.Instance.offlineVRRig);

        /// <summary>The closest player who is or is not tagged, or null.</summary>
        protected static VRRig Nearest(bool tagged, out float distance)
        {
            VRRig nearest = null;
            distance = float.MaxValue;
            var player = GTPlayer.Instance;
            if (player == null) return null;
            foreach (var rig in Draw.OtherPlayers())
            {
                if (Tagged(rig) != tagged) continue;
                float away = Vector3.Distance(rig.transform.position, player.headCollider.transform.position);
                if (away < distance) (nearest, distance) = (rig, away);
            }
            return nearest;
        }
    }

    public sealed class TagReach : AdvantageModule
    {
        public override string Id => "tag_reach";
        public override string Name => "Tag reach";
        public override string About => "How close your hands have to get. The game uses 3 cm";
        public override string Group => "Tagging";
        public override float Min => 3;
        public override float Max => 100;
        public override float Default => 30;
        public override string Suffix => " cm";

        public override void EveryFrame(float value)
        {
            if (GorillaTagger.Instance != null) GorillaTagger.Instance.SetTagRadiusOverrideThisFrame(value / 100);
        }

        // It lasts for a single frame anyway.
        public override void Undo() { }
    }

    public sealed class ShowTagReach : AdvantageModule
    {
        public override string Id => "show_tag_reach";
        public override string Name => "Show tag reach";
        public override string About => "A ball around each hand, exactly as large as the area that tags";
        public override string Group => "Tagging";
        readonly Draw.Shapes balls = new Draw.Shapes(PrimitiveType.Sphere);
        readonly Draw.Lines rings = new Draw.Lines();
        static readonly Color Fill = new Color(1f, 0.45f, 0f, 0.18f), Edge = new Color(1f, 0.45f, 0f, 0.9f);

        public override void EveryFrame(float value)
        {
            var (tagger, player, camera) = (GorillaTagger.Instance, GTPlayer.Instance, Draw.View());
            if (tagger == null || player == null || camera == null) return;
            float radius = tagger.sphereCastRadius * player.scale;
            balls.Begin();
            rings.Begin();
            foreach (var hand in new[] { tagger.leftHandTransform, tagger.rightHandTransform })
            {
                balls.Add(Fill, hand.position, Quaternion.identity, Vector3.one * radius * 2);
                var facing = Quaternion.LookRotation(hand.position - camera.transform.position);
                var points = Enumerable.Range(0, 32).Select(i =>
                    hand.position + facing * (Quaternion.Euler(0, 0, i * 360f / 32) * Vector3.up) * radius);
                rings.Add(Edge, 0.004f * player.scale, true, points.ToArray());
            }
            balls.End();
            rings.End();
        }

        public override void Undo()
        {
            balls.Clear();
            rings.Clear();
        }
    }

    public sealed class TaggerAlarm : AdvantageModule
    {
        public override string Id => "tagger_alarm";
        public override string Name => "Tagger alarm";
        public override string About => "Vibrates and warns you when a tagged player gets this close";
        public override string Group => "Awareness";
        public override float Min => 3;
        public override float Max => 30;
        public override float Default => 10;
        public override string Suffix => " m";
        float next;

        public override void Apply(float value)
        {
            var rig = MeTagged ? null : Nearest(true, out _);
            float distance = 0;
            if (rig != null) distance = Vector3.Distance(rig.transform.position, GTPlayer.Instance.headCollider.transform.position);
            if (rig == null || distance > value) { Hud.EndMessage("tagger"); return; }
            Hud.Message("tagger", $"Tagger {distance:0} m away", 1);
            if (Time.unscaledTime < next) return;
            // Faster as they come closer.
            next = Time.unscaledTime + Mathf.Lerp(0.25f, 1.5f, distance / value);
            GorillaTagger.Instance.StartVibration(true, 0.5f, 0.1f);
            GorillaTagger.Instance.StartVibration(false, 0.5f, 0.1f);
        }

        public override void Undo() => Hud.EndMessage("tagger");
    }

    public sealed class NearestLine : AdvantageModule
    {
        public override string Id => "nearest_line";
        public override string Name => "Nearest player line";
        public override string About => "To the closest one you can tag, or the closest one who can tag you";
        public override string Group => "Awareness";
        readonly Draw.Lines line = new Draw.Lines();

        public override void EveryFrame(float value)
        {
            line.Begin();
            bool chasing = MeTagged;
            var rig = Nearest(!chasing, out _);
            if (rig != null)
                line.Add(chasing ? Draw.Untagged : Draw.Tagged, 0.02f, false,
                    GTPlayer.Instance.RightHand.controllerTransform.position, rig.transform.position);
            line.End();
        }

        public override void Undo() => line.Clear();
    }

    public sealed class PlayersLeft : AdvantageModule
    {
        public override string Id => "players_left";
        public override string Name => "Players left";
        public override string About => "How many are not tagged yet, in the corner of your view";
        public override string Group => "Awareness";

        public override void Apply(float value)
        {
            var others = Draw.OtherPlayers().ToList();
            int tagged = others.Count(Tagged) + (MeTagged ? 1 : 0), all = others.Count + 1;
            Hud.Line("b", others.Count == 0 ? "Nobody else here" : $"{all - tagged} of {all} not tagged");
        }

        public override void Undo() => Hud.Line("b", null);
    }
}
