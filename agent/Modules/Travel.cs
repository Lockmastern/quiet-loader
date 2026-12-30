using GorillaLocomotion;
using UnityEngine;

namespace QuietAgent.Modules
{
    public sealed class Jetpack : MovementModule
    {
        public override string Id => "jetpack";
        public override string Name => "Jetpack";
        public override string About => Controls.How("Hold", Button.Jetpack);
        public override string Group => "Getting around";
        public override float Min => 2;
        public override float Max => 30;
        public override float Default => 8;
        public override string Suffix => " m/s²";

        public override void EveryPhysicsStep(float value)
        {
            var player = GTPlayer.Instance;
            if (player == null || Fly.Flying || !Controls.Held(Button.Jetpack)) return;
            // On top of what gravity takes away.
            player.playerRigidBody.AddForce(Vector3.up * value - Physics.gravity, ForceMode.Acceleration);
        }

        public override void Undo() { }
    }

    public sealed class Dash : MovementModule
    {
        public override string Id => "dash";
        public override string Name => "Dash";
        public override string About => $"A burst where you look. {Controls.How("Press", Button.Dash)}";
        public override string Group => "Getting around";
        public override float Min => 5;
        public override float Max => 40;
        public override float Default => 12;
        public override string Suffix => " m/s";
        bool held;

        public override void EveryFrame(float value)
        {
            bool now = Controls.Held(Button.Dash);
            var player = GTPlayer.Instance;
            if (now && !held && player != null)
                player.playerRigidBody.linearVelocity = player.headCollider.transform.forward * value;
            held = now;
        }

        public override void Undo() => held = false;
    }

    public sealed class WallWalk : MovementModule
    {
        const float Reach = 2;

        public override string Id => "wall_walk";
        public override string Name => "Wall walk";
        public override string About => $"Pulls you onto the nearest wall. {Controls.How("Hold", Button.WallWalk)}";
        public override string Group => "Climbing";
        public override float Min => 5;
        public override float Max => 30;
        public override float Default => 10;
        public override string Suffix => " m/s²";

        public override void EveryPhysicsStep(float value)
        {
            var player = GTPlayer.Instance;
            if (player == null || !Controls.Held(Button.WallWalk)) return;
            var from = player.headCollider.transform.position;
            RaycastHit? wall = null;
            for (int i = 0; i < 16; i++)
            {
                var direction = Quaternion.Euler(0, i * 22.5f, 0) * Vector3.forward;
                if (Physics.Raycast(from, direction, out var hit, Reach * player.scale, player.locomotionEnabledLayers, QueryTriggerInteraction.Ignore)
                    && Mathf.Abs(hit.normal.y) < 0.7f && (wall == null || hit.distance < wall.Value.distance)) wall = hit;
            }
            if (wall == null) return;
            player.playerRigidBody.AddForce(-wall.Value.normal * value - Physics.gravity, ForceMode.Acceleration);
        }

        public override void Undo() { }
    }

    public sealed class Grapple : MovementModule
    {
        public override string Id => "grapple";
        public override string Name => "Grappling hook";
        public override string About => $"Pulls you where you point. {Controls.How("Hold", Button.Grapple)}";
        public override string Group => "Getting around";
        public override float Min => 5;
        public override float Max => 40;
        public override float Default => 15;
        public override string Suffix => " m/s";
        readonly Draw.Lines rope = new Draw.Lines();
        Vector3? hook;
        bool held;

        public override void EveryFrame(float value)
        {
            var player = GTPlayer.Instance;
            if (player == null) return;
            bool now = !WebSwing.Has(Button.Grapple) && Controls.Held(Button.Grapple);
            var view = Draw.View();
            var aim = Controls.VR || view == null ? Finger.Aim(player) : new Ray(view.transform.position, view.transform.forward);
            if (now && !held && Physics.Raycast(aim, out var hit, 100, player.locomotionEnabledLayers, QueryTriggerInteraction.Ignore))
                hook = hit.point;
            held = now;
            if (!now) hook = null;
            rope.Begin();
            // From below the view on a monitor, where the hand is out of sight.
            var start = Controls.VR || view == null ? aim.origin : aim.GetPoint(0.6f) + (view.transform.right - view.transform.up) * 0.3f;
            if (hook.HasValue) rope.Add(Color.white, 0.015f * player.scale, false, start, hook.Value);
            rope.End();
        }

        public override void EveryPhysicsStep(float value)
        {
            var player = GTPlayer.Instance;
            if (player == null || !hook.HasValue) return;
            var way = hook.Value - player.headCollider.transform.position;
            // Slows down on arrival instead of bouncing off.
            float speed = Mathf.Min(value, Mathf.Max(0, way.magnitude - 0.8f * player.scale) * 5);
            player.playerRigidBody.linearVelocity = way.normalized * speed;
            player.playerRigidBody.AddForce(-Physics.gravity, ForceMode.Acceleration);
        }

        public override void Undo()
        {
            hook = null;
            held = false;
            rope.Clear();
        }
    }

    public sealed class Checkpoint : MovementModule
    {
        const float HoldTime = 0.5f;

        public override string Id => "checkpoint";
        public override string Name => "Checkpoint";
        public override string About => Controls.VR ? $"{Controls.How("Hold", Button.Save)} to save a spot, tap to return"
            : $"Save a spot: {Controls.Name(Button.Save)}. Return: {Controls.Name(Button.Return)}";
        public override string Group => "Getting around";
        readonly Draw.Lines mark = new Draw.Lines();
        (Vector3 Position, Quaternion Rotation, Vector3 Feet)? saved;
        float? since;
        bool done;

        public override void EveryFrame(float value)
        {
            var player = GTPlayer.Instance;
            if (player == null) return;
            if (Controls.VR)
            {
                if (!WebSwing.Has(Button.Save) && Controls.Held(Button.Save))
                {
                    since ??= Time.unscaledTime;
                    if (!done && Time.unscaledTime - since > HoldTime) { done = true; Save(player); }
                }
                else
                {
                    // Opening the menu also lets go of the button.
                    if (since.HasValue && !done && !Controls.MenuOpen && !Controls.Listening) Return(player);
                    since = null;
                    done = false;
                }
            }
            else
            {
                bool save = Controls.Held(Button.Save), back = Controls.Held(Button.Return);
                if (save && !done) Save(player);
                if (back && !done) Return(player);
                done = save || back;
            }
            mark.Begin();
            if (saved.HasValue)
                mark.Add(new Color(0.3f, 0.7f, 1f, 0.8f), 0.03f, false, saved.Value.Feet, saved.Value.Feet + Vector3.up * 2);
            mark.End();
        }

        void Save(GTPlayer player)
        {
            var body = player.playerRigidBody;
            var head = player.headCollider.transform.position;
            saved = (body.position, body.rotation, head + Vector3.down * 0.5f * player.scale);
            Hud.Message("checkpoint", "Spot saved", 1.5f);
            GorillaTagger.Instance.StartVibration(true, 0.5f, 0.1f);
        }

        void Return(GTPlayer player)
        {
            if (saved.HasValue) player.TeleportTo(saved.Value.Position, saved.Value.Rotation);
            else Hud.Message("checkpoint", "No spot saved yet", 1.5f);
        }

        public override void Undo()
        {
            saved = null;
            since = null;
            done = false;
            mark.Clear();
            Hud.EndMessage("checkpoint");
        }
    }
}
