using System.Collections.Generic;
using System.Linq;
using GorillaLocomotion;
using UnityEngine;

namespace QuietAgent.Modules
{
    public sealed class LandingMarker : OverlayModule
    {
        const float Interval = 0.04f;

        public override string Id => "landing_marker";
        public override string Name => "Landing marker";
        public override string About => "The arc you are flying, and a ring where you will land";
        static readonly Color Arc = new Color(0.4f, 0.8f, 1f, 0.55f), Ring = new Color(0.4f, 0.8f, 1f, 0.95f);
        readonly Draw.Lines lines = new Draw.Lines();

        public override void EveryFrame(float value)
        {
            lines.Begin();
            var player = GTPlayer.Instance;
            if (player != null && !Fly.Flying && !player.IsHandTouching(true) && !player.IsHandTouching(false)
                && player.playerRigidBody.linearVelocity.magnitude > 2) Show(player);
            lines.End();
        }

        void Show(GTPlayer player)
        {
            var speed = player.playerRigidBody.linearVelocity;
            var at = player.bodyCollider.transform.position;
            var points = new List<Vector3> { at };
            for (float time = 0; time < 5; time += Interval)
            {
                speed += Physics.gravity * Gravity.Share * Interval;
                var next = at + speed * Interval;
                if (Physics.Linecast(at, next, out var hit, player.locomotionEnabledLayers, QueryTriggerInteraction.Ignore))
                {
                    points.Add(hit.point);
                    var facing = Quaternion.FromToRotation(Vector3.up, hit.normal);
                    var ring = Enumerable.Range(0, 28).Select(i =>
                        hit.point + hit.normal * 0.03f + facing * (Quaternion.Euler(0, i * 360f / 28, 0) * Vector3.forward) * 0.3f * player.scale);
                    lines.Add(Ring, 0.025f * player.scale, true, ring.ToArray());
                    break;
                }
                points.Add(at = next);
            }
            // Right in front of the eyes it would be a thick bar.
            var eye = player.headCollider.transform.position;
            points.RemoveAll(p => Vector3.Distance(p, eye) < 1.2f * player.scale);
            if (points.Count > 1) lines.Add(Arc, 0.012f * player.scale, false, points.ToArray());
        }

        public override void Undo() => lines.Clear();
    }

    public sealed class SpeedLines : OverlayModule
    {
        const int Count = 30;
        const float Ahead = 9;

        public override string Id => "speed_lines";
        public override string Name => "Speed lines";
        public override string About => "Streaks fly past you when you are faster than this";
        public override float Min => 3;
        public override float Max => 30;
        public override float Default => 8;
        public override string Suffix => " m/s";
        readonly List<Vector3> places = new List<Vector3>();
        readonly Draw.Lines lines = new Draw.Lines();
        float strength;

        public override void EveryFrame(float value)
        {
            lines.Begin();
            var (camera, player) = (Draw.View(), GTPlayer.Instance);
            var speed = player != null ? player.playerRigidBody.linearVelocity : Vector3.zero;
            strength = Mathf.MoveTowards(strength, speed.magnitude > value ? 1 : 0, Time.deltaTime * 4);
            if (camera == null || strength == 0 || speed.magnitude < 0.5f) places.Clear();
            else
            {
                var eye = camera.transform.position;
                var way = speed.normalized;
                while (places.Count < Count) places.Add(eye + Place(way, Random.Range(-1, Ahead)));
                for (int i = 0; i < Count; i++)
                {
                    var from = places[i] - eye;
                    if (Vector3.Dot(from, way) < -1 || from.magnitude > Ahead * 1.6f) places[i] = eye + Place(way, Ahead);
                    lines.Add(new Color(1, 1, 1, 0.45f * strength), 0.008f, false, places[i], places[i] + way * Mathf.Min(1.5f, speed.magnitude * 0.05f));
                }
            }
            lines.End();
        }

        /// <summary>Around the way ahead, but not in it.</summary>
        static Vector3 Place(Vector3 way, float ahead)
        {
            var side = Vector3.Cross(way, Mathf.Abs(way.y) < 0.9f ? Vector3.up : Vector3.right).normalized;
            return way * ahead + Quaternion.AngleAxis(Random.Range(0, 360f), way) * side * Random.Range(1.2f, 4f);
        }

        public override void Undo()
        {
            places.Clear();
            lines.Clear();
            strength = 0;
        }
    }
}
