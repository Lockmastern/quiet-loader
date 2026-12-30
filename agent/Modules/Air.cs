using System.Collections.Generic;
using GorillaLocomotion;
using UnityEngine;

namespace QuietAgent.Modules
{
    public abstract class AirModule : MovementModule
    {
        public override string Group => "In the air";

        /// <summary>Whether nothing holds the player.</summary>
        protected static bool Free(GTPlayer player) =>
            player != null && !Fly.Flying && !player.isClimbing && !player.IsHandTouching(true) && !player.IsHandTouching(false);
    }

    public sealed class WebSwing : AirModule
    {
        public override string Id => "web_swing";
        public override string Name => "Web swing";
        public override string About => $"Swing on a rope. {Controls.How("Hold", Button.SwingLeft, Button.SwingRight)}";
        public override float Max => 20;
        public override float Default => 4;
        public override string Suffix => " m/s";
        public override string[] Replaces => new[] { Takes(Button.Grapple) ? "grapple" : null, Takes(Button.Save) ? "checkpoint" : null };
        /// <summary>Whether this module is on and uses the same button.</summary>
        public static bool Has(Button button) => On && Takes(button);
        static bool Takes(Button button) => Controls.Same(button, Button.SwingLeft) || Controls.Same(button, Button.SwingRight);
        /// <summary>The grappling hook and the checkpoint leave the triggers alone.</summary>
        public static bool On { get; private set; }

        sealed class Rope { public Vector3? End; public float Length; public bool Held; }
        readonly Rope[] ropes = { new Rope(), new Rope() };
        readonly Draw.Lines lines = new Draw.Lines();

        static Ray From(GTPlayer player, bool left)
        {
            var view = Draw.View();
            return Controls.VR || view == null ? Finger.Aim(player, left) : new Ray(view.transform.position, view.transform.forward);
        }

        public override void EveryFrame(float value)
        {
            On = true;
            var player = GTPlayer.Instance;
            if (player == null) return;
            lines.Begin();
            for (int i = 0; i < 2; i++)
            {
                var rope = ropes[i];
                bool now = Controls.Held(i == 0 ? Button.SwingLeft : Button.SwingRight);
                var aim = From(player, i == 0);
                if (now && !rope.Held && Physics.Raycast(aim, out var hit, 60, player.locomotionEnabledLayers, QueryTriggerInteraction.Ignore))
                {
                    rope.End = hit.point;
                    rope.Length = Vector3.Distance(hit.point, player.headCollider.transform.position);
                }
                rope.Held = now;
                if (!now) rope.End = null;
                if (!rope.End.HasValue) continue;
                var view = Draw.View();
                var start = Controls.VR || view == null ? aim.origin : aim.GetPoint(0.6f) + (view.transform.right - view.transform.up) * 0.3f;
                lines.Add(Color.white, 0.012f * player.scale, false, start, rope.End.Value);
            }
            lines.End();
        }

        // The slider is how fast the rope gets shorter.
        public override void EveryPhysicsStep(float value)
        {
            var player = GTPlayer.Instance;
            if (player == null) return;
            var body = player.playerRigidBody;
            foreach (var rope in ropes)
            {
                if (!rope.End.HasValue) continue;
                rope.Length = Mathf.Max(1.5f * player.scale, rope.Length - value * Time.fixedDeltaTime);
                var way = rope.End.Value - player.headCollider.transform.position;
                float over = way.magnitude - rope.Length;
                if (over <= 0) continue;
                way.Normalize();
                // The rope only pulls. Speed along the swing stays.
                float inward = Vector3.Dot(body.linearVelocity, way), want = Mathf.Min(over * 8, value + 6);
                if (inward < want) body.linearVelocity += way * (want - inward);
            }
        }

        public override void Undo()
        {
            On = false;
            foreach (var rope in ropes) { rope.End = null; rope.Held = false; }
            lines.Clear();
        }
    }

    public sealed class Glide : AirModule
    {
        const float Fall = 1.5f;

        public override string Id => "glide";
        public override string Name => "Glide";
        public override string About => Controls.VR ? "Sail forward while you fall. Spread your arms" : $"Sail forward while you fall. {Controls.How("Hold", Button.Glide)}";
        public override float Min => 4;
        public override float Max => 30;
        public override float Default => 12;
        public override string Suffix => " m/s";

        static bool Spread(GTPlayer player)
        {
            if (!Controls.VR) return Controls.Held(Button.Glide);
            var head = player.headCollider.transform.position;
            Vector3 left = player.LeftHand.controllerTransform.position - head, right = player.RightHand.controllerTransform.position - head;
            left.y = right.y = 0;
            float far = 0.45f * player.scale;
            return left.magnitude > far && right.magnitude > far && Vector3.Dot(left.normalized, right.normalized) < -0.5f;
        }

        public override void EveryPhysicsStep(float value)
        {
            var player = GTPlayer.Instance;
            if (!Free(player)) return;
            var speed = player.playerRigidBody.linearVelocity;
            if (speed.y > -0.5f || !(Controls.Held(Button.Glide) || Spread(player))) return;
            var ahead = Vector3.ProjectOnPlane(player.headCollider.transform.forward, Vector3.up).normalized * value;
            var level = Vector3.MoveTowards(new Vector3(speed.x, 0, speed.z), ahead, 12 * Time.fixedDeltaTime);
            player.playerRigidBody.linearVelocity = new Vector3(level.x, Mathf.Max(speed.y, -Fall), level.z);
        }

        public override void Undo() { }
    }

    public sealed class AirControl : AirModule
    {
        const float Fastest = 12;

        public override string Id => "air_control";
        public override string Name => "Air control";
        public override string About => "Steer while you are in the air. VR: left stick. Monitor: WASD";
        public override float Min => 5;
        public override float Max => 40;
        public override float Default => 15;
        public override string Suffix => " m/s²";

        public override void EveryPhysicsStep(float value)
        {
            var player = GTPlayer.Instance;
            if (!Free(player)) return;
            var stick = Controls.Steer;
            if (stick == Vector2.zero) return;
            var way = Quaternion.Euler(0, player.headCollider.transform.eulerAngles.y, 0) * new Vector3(stick.x, 0, stick.y);
            var body = player.playerRigidBody;
            // It can always slow you down, but not make you endlessly fast.
            if (Vector3.Dot(body.linearVelocity, way.normalized) < Fastest) body.AddForce(way * value, ForceMode.Acceleration);
        }

        public override void Undo() { }
    }

    public sealed class AirBrake : AirModule
    {
        public override string Id => "air_brake";
        public override string Name => "Air brake";
        public override string About => $"Stops you in the air. {Controls.How("Hold", Button.Brake)}";

        public override void EveryPhysicsStep(float value)
        {
            var player = GTPlayer.Instance;
            if (!Free(player) || !Controls.Held(Button.Brake)) return;
            player.playerRigidBody.linearVelocity = Vector3.zero;
            player.playerRigidBody.AddForce(-Physics.gravity, ForceMode.Acceleration);
        }

        public override void Undo() { }
    }

    public sealed class Rewind : MovementModule
    {
        const float Interval = 0.1f;

        public override string Id => "rewind";
        public override string Name => "Rewind";
        public override string About => $"Back along your last 10 seconds. {Controls.How("Hold", Button.Rewind)}";
        public override string Group => "Getting around";
        readonly List<Vector3> path = new List<Vector3>();
        float next;
        bool back;

        public override void EveryPhysicsStep(float value)
        {
            var player = GTPlayer.Instance;
            if (player == null) return;
            var body = player.playerRigidBody;
            bool was = back;
            back = Controls.Held(Button.Rewind) && path.Count > 0;
            if (!back)
            {
                if (was) body.linearVelocity = Vector3.zero;
                if (Time.time < next) return;
                next = Time.time + Interval;
                if (path.Count > 0 && Vector3.Distance(path[path.Count - 1], body.position) < 0.05f) return;
                // A jump this long was a teleport. Going back through the walls between would not end well.
                if (path.Count > 0 && Vector3.Distance(path[path.Count - 1], body.position) > 12) path.Clear();
                path.Add(body.position);
                if (path.Count > 10 / Interval) path.RemoveAt(0);
                return;
            }
            // Twice as fast as it happened.
            while (path.Count > 1 && Vector3.Distance(path[path.Count - 1], body.position) < 0.15f) path.RemoveAt(path.Count - 1);
            var way = path[path.Count - 1] - body.position;
            if (path.Count == 1 && way.magnitude < 0.15f) { path.Clear(); return; }
            float pace = path.Count > 1 ? Vector3.Distance(path[path.Count - 1], path[path.Count - 2]) / Interval * 2 : 4;
            body.linearVelocity = Vector3.ClampMagnitude(way / Time.fixedDeltaTime, Mathf.Clamp(pace, 4, 60));
            body.AddForce(-Physics.gravity, ForceMode.Acceleration);
        }

        public override void Undo()
        {
            path.Clear();
            back = false;
        }
    }
}
