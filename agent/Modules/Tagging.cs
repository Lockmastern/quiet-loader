using System.Collections.Generic;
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
        static readonly Color Fill = new Color(1f, 0.45f, 0f, 0.18f), Edge = new Color(1f, 0.45f, 0f, 0.9f),
            NearFill = new Color(0.2f, 1f, 0.3f, 0.35f), NearEdge = new Color(0.2f, 1f, 0.3f, 1f);

        public override void EveryFrame(float value)
        {
            var (tagger, player, camera) = (GorillaTagger.Instance, GTPlayer.Instance, Draw.View());
            if (tagger == null || player == null || camera == null) return;
            float radius = tagger.sphereCastRadius * player.scale;
            balls.Begin();
            rings.Begin();
            foreach (var hand in new[] { tagger.leftHandTransform, tagger.rightHandTransform })
            {
                bool near = ReachLight.On && ReachLight.Near(hand.position, radius);
                Color fill = near ? NearFill : Fill, edge = near ? NearEdge : Edge;
                balls.Add(fill, hand.position, Quaternion.identity, Vector3.one * radius * 2);
                var facing = Quaternion.LookRotation(hand.position - camera.transform.position);
                var points = Enumerable.Range(0, 32).Select(i =>
                    hand.position + facing * (Quaternion.Euler(0, 0, i * 360f / 32) * Vector3.up) * radius);
                rings.Add(edge, 0.004f * player.scale, true, points.ToArray());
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

    public sealed class ReachLight : AdvantageModule
    {
        static readonly Collider[] found = new Collider[16];

        public override string Id => "reach_light";
        public override string Name => "In reach light";
        public override string About => "Show tag reach turns green when you can touch someone";
        public override string Group => "Tagging";
        public static bool On { get; private set; }

        /// <summary>The same check as the game's own.</summary>
        public static bool Near(Vector3 hand, float radius)
        {
            int count = Physics.OverlapSphereNonAlloc(hand, radius, found, UnityLayer.GorillaTagCollider.ToLayerMask(), QueryTriggerInteraction.Collide);
            var others = Draw.OtherPlayers().ToList();
            for (int i = 0; i < count; i++)
                if (others.Contains(found[i].GetComponentInParent<VRRig>())) return true;
            return false;
        }

        public override void Apply(float value) => On = true;
        public override void Undo() => On = false;
    }

    /// <summary>Notices whom you tag.</summary>
    sealed class TagWatch
    {
        readonly Dictionary<int, float> touched = new Dictionary<int, float>();
        HashSet<int> tagged = new HashSet<int>();
        /// <summary>The room at the last look, or null.</summary>
        public string Room { get; private set; }

        public void EveryFrame()
        {
            // Set by the game while your hand is on a player you can tag.
            var other = GorillaTagger.Instance != null ? GorillaTagger.Instance.otherPlayer : null;
            if (other != null && !other.IsNull) touched[other.ActorNumber] = Time.unscaledTime;
        }

        /// <summary>How many you tagged since the last look. Call it a few times a second.</summary>
        public int Look()
        {
            var network = NetworkSystem.Instance;
            string now = network != null && network.InRoom ? network.RoomName : null;
            var current = new HashSet<int>();
            foreach (var rig in Draw.OtherPlayers())
                if (rig.setMatIndex > 0 && rig.Creator != null) current.Add(rig.Creator.ActorNumber);
            int count = 0;
            if (now != Room) touched.Clear();
            else
                foreach (int actor in current)
                    // Tagged since the last look, and by you a moment ago.
                    if (!tagged.Contains(actor) && touched.TryGetValue(actor, out float at) && Time.unscaledTime - at <= 2) count++;
            (Room, tagged) = (now, current);
            return count;
        }
    }

    public sealed class TagCounter : AdvantageModule
    {
        public override string Id => "tag_counter";
        public override string Name => "Tag counter";
        public override string About => "Your tags in this room, with a sound for each";
        public override string Group => "Tagging";
        TagWatch watch = new TagWatch();
        string room;
        int count;

        public override void EveryFrame(float value) => watch.EveryFrame();

        public override void Apply(float value)
        {
            int more = watch.Look();
            if (watch.Room != room) (room, count) = (watch.Room, 0);
            count += more;
            for (int i = 0; i < more; i++) Chime.Play(1320, 0.3f);
            Hud.Line("d", room == null ? null : $"Tags: {count}");
        }

        public override void Undo()
        {
            watch = new TagWatch();
            (room, count) = (null, 0);
            Hud.Line("d", null);
        }
    }

    public sealed class TaggerArrows : AdvantageModule
    {
        public override string Id => "tagger_arrows";
        public override string Name => "Tagger arrows";
        public override string About => "Arrows that point at taggers you cannot see, up to this far away";
        public override string Group => "Awareness";
        public override float Min => 5;
        public override float Max => 60;
        public override float Step => 5;
        public override float Default => 25;
        public override string Suffix => " m";
        readonly Sprites arrows = new Sprites(3930, Draw.Arrow());

        public override void EveryFrame(float value)
        {
            var camera = Draw.View();
            if (camera == null) return;
            arrows.Begin();
            if (!MeTagged)
                foreach (var rig in Draw.OtherPlayers())
                {
                    var way = camera.transform.InverseTransformPoint(rig.transform.position);
                    if (!Tagged(rig) || way.magnitude > value) continue;
                    var seen = camera.WorldToViewportPoint(rig.transform.position);
                    if (seen.z > 0 && seen.x > 0.05f && seen.x < 0.95f && seen.y > 0.05f && seen.y < 0.95f) continue;
                    // Like a compass: up is ahead, down is behind.
                    float angle = Mathf.Atan2(way.x, way.z);
                    float close = 1 - way.magnitude / value;
                    var color = Draw.Tagged;
                    color.a = 0.45f + 0.55f * close;
                    arrows.Add(camera, color, new Vector2(Mathf.Sin(angle), Mathf.Cos(angle)) * 0.34f, Vector2.one * Mathf.Lerp(0.05f, 0.09f, close), -angle * Mathf.Rad2Deg);
                }
            arrows.End();
        }

        public override void Undo() => arrows.Clear();
    }

    public sealed class SurvivalTimer : AdvantageModule
    {
        public override string Id => "survival_timer";
        public override string Name => "Survival timer";
        public override string About => "How long you have not been tagged, and your best time";
        public override string Group => "Awareness";
        float? since;
        float best;

        static string Clock(float seconds) => $"{(int)seconds / 60}:{(int)seconds % 60:00}";

        public override void Apply(float value)
        {
            // Alone there is nobody to run from.
            if (MeTagged || !Draw.OtherPlayers().Any()) since = null;
            else since ??= Time.unscaledTime;
            float now = since.HasValue ? Time.unscaledTime - since.Value : 0;
            best = Mathf.Max(best, now);
            string state = since.HasValue ? "Free for " + Clock(now) : MeTagged ? "Tagged" : "Nobody else here";
            Hud.Line("c", $"{state}, best {Clock(best)}");
        }

        public override void Undo()
        {
            since = null;
            Hud.Line("c", null);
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

    public sealed class EscapeArrow : AdvantageModule
    {
        public override string Id => "escape_arrow";
        public override string Name => "Escape arrow";
        public override string About => "Points the way away from the closest tagger";
        public override string Group => "Awareness";
        readonly Draw.Lines arrow = new Draw.Lines();

        public override void EveryFrame(float value)
        {
            arrow.Begin();
            var player = GTPlayer.Instance;
            var tagger = Nearest(true, out _);
            if (player != null && tagger != null && !MeTagged)
            {
                var head = player.headCollider.transform.position;
                var away = head - tagger.transform.position;
                away.y = 0;
                if (away.sqrMagnitude > 0.01f)
                {
                    float s = player.scale;
                    var dir = away.normalized;
                    var right = Vector3.Cross(Vector3.up, dir);
                    var start = head + Vector3.down * 0.3f * s + dir * 0.8f * s;
                    var tip = start + dir * 1.2f * s;
                    arrow.Add(Draw.Untagged, 0.03f * s, false, start, tip);
                    arrow.Add(Draw.Untagged, 0.03f * s, false, tip, tip - dir * 0.4f * s + right * 0.3f * s);
                    arrow.Add(Draw.Untagged, 0.03f * s, false, tip, tip - dir * 0.4f * s - right * 0.3f * s);
                }
            }
            arrow.End();
        }

        public override void Undo() => arrow.Clear();
    }

    public sealed class TaggerDistance : AdvantageModule
    {
        public override string Id => "tagger_distance";
        public override string Name => "Tagger distance";
        public override string About => "How far the closest tagger is, in the corner of your view";
        public override string Group => "Awareness";

        public override void Apply(float value)
        {
            var tagger = Nearest(true, out float distance);
            Hud.Line("c", tagger == null ? null : $"Tagger {distance:0.0} m");
        }

        public override void Undo() => Hud.Line("c", null);
    }

    /// <summary>
    /// Point your right hand at a player to tag them, when the game already lets you tag (you are
    /// "it" or infected). It uses the game's own tag, so it respects the cooldown and the master.
    /// Works only in private and modded rooms.
    /// </summary>
    public sealed class TagGun : AdvantageModule
    {
        public override string Id => "tag_gun";
        public override string Name => "Tag gun";
        public override string About => "Point your right hand at a player to tag them when you are a tagger. Private and modded rooms only";
        public override string Group => "Tagging";
        public override float Min => 3;
        public override float Max => 40;
        public override float Default => 15;
        public override string Suffix => " m";
        float cool;

        public override void EveryFrame(float value)
        {
            cool -= Time.deltaTime;
            if (cool > 0 || !Allowed()) return;
            var player = GTPlayer.Instance;
            var game = GorillaGameManager.instance;
            var me = NetworkSystem.Instance != null ? NetworkSystem.Instance.LocalPlayer : null;
            if (player == null || game == null || me == null) return;
            var hand = player.RightHand.controllerTransform;
            if (hand == null) return;
            VRRig best = null;
            float bestAngle = 18f;
            foreach (var rig in Draw.OtherPlayers())
            {
                if (rig.Creator == null) continue;
                var to = rig.transform.position - hand.position;
                if (to.magnitude > value * player.scale) continue;
                float angle = Vector3.Angle(hand.forward, to);
                if (angle < bestAngle) { bestAngle = angle; best = rig; }
            }
            // Only when the game itself would allow the tag.
            if (best == null || !game.LocalCanTag(me, best.Creator)) return;
            GorillaGameModes.GameMode.ReportTag(best.Creator);
            cool = 0.5f;
        }

        // Its own check, whatever the other modules do: not on strangers in a normal public room.
        static bool Allowed()
        {
            var network = NetworkSystem.Instance;
            return network == null || !network.InRoom || network.SessionIsPrivate
                || (network.GameModeString ?? "").IndexOf("MODDED", System.StringComparison.OrdinalIgnoreCase) >= 0;
        }

        public override void Undo() => cool = 0;
    }
}
