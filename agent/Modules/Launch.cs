using GorillaLocomotion;
using UnityEngine;

namespace QuietAgent.Modules
{
    public sealed class SpeedLimit : MovementModule
    {
        public override string Id => "speed_limit";
        public override string Name => "Speed limit";
        public override string About => "The fastest a push can send you. The game stops at about 6.5";
        public override string Group => "Speed and gravity";
        public override float Min => 7;
        public override float Max => 60;
        public override float Default => 20;
        public override string Suffix => " m/s";

        // The game sets its own limit again all the time, so this gives back what the limit took.
        public override void EveryFrame(float value)
        {
            var player = GTPlayer.Instance;
            if (player == null || !player.didAJump || player.disableMovement || player.enableHoverMode || player.turnedThisFrame) return;
            var body = player.playerRigidBody;
            // The hand can be off the wall again by now, but the launch follows its push. Being knocked away does not.
            bool pushed = player.IsHandTouching(true) || player.IsHandTouching(false)
                || Vector3.Angle(body.linearVelocity, player.AveragedVelocity) < 10;
            if (!pushed) return;
            float given = body.linearVelocity.magnitude;
            // Slower than the game's limit, so nothing was cut off.
            if (given < player.maxJumpSpeed * player.scale * 0.95f) return;
            float wanted = Mathf.Min(player.jumpMultiplier * player.siJumpMultiplier * player.AveragedVelocity.magnitude, value * player.scale);
            if (wanted > given) body.linearVelocity *= wanted / given;
        }

        public override void Undo() { }
    }

    public sealed class PullMod : MovementModule
    {
        public override string Id => "pull_mod";
        public override string Name => "Pull mod";
        public override string About => $"Flies further when you push off. {Controls.How("Hold", Button.Pull)}";
        public override string Group => "Speed and gravity";
        public override float Min => 1;
        public override float Max => 40;
        public override float Default => 6;
        public override string Suffix => " m/s";
        /// <summary>Platforms leaves its button alone.</summary>
        public static bool On { get; private set; }
        public override string[] Replaces => Controls.Same(Button.Pull, Button.RightPlatform) || Controls.Same(Button.Pull, Button.LeftPlatform)
            ? new[] { "platforms" } : new string[0];
        bool touched;

        public override void EveryFrame(float value)
        {
            On = true;
            var player = GTPlayer.Instance;
            if (player == null) return;
            bool touches = player.IsHandTouching(true) || player.IsHandTouching(false);
            bool left = touched && !touches;
            touched = touches;
            if (!left || !Controls.Held(Button.Pull)) return;
            var body = player.playerRigidBody;
            if (body.linearVelocity.magnitude < 1) return;
            // Mostly forward. A pull straight up would only throw you into the ceiling.
            var way = body.linearVelocity.normalized;
            way.y *= 0.3f;
            body.linearVelocity += way * value * player.scale;
        }

        public override void Undo() => On = touched = false;
    }

    public sealed class Bounce : MovementModule
    {
        public override string Id => "bounce";
        public override string Name => "Bounce";
        public override string About => "Throws you back up when you land, as strongly as this";
        public override string Group => "Speed and gravity";
        public override float Min => 10;
        public override float Max => 120;
        public override float Step => 5;
        public override float Default => 70;
        public override string Suffix => "%";
        float falling, up;
        int steps;

        public override void EveryPhysicsStep(float value)
        {
            var player = GTPlayer.Instance;
            if (player == null) return;
            var body = player.playerRigidBody;
            float speed = body.linearVelocity.y;
            // A fall that ends from one step to the next hit something.
            if (falling < -2 && speed > falling + 1.5f && speed < 1 && !Fly.Flying)
            {
                up = -falling * value / 100;
                steps = 4;
                // Lifts the hands off, so they do not hold you down.
                player.ApplyClampedKnockback(Vector3.up, up, 1, true);
            }
            // The landing goes on for a few steps and would take most of it away again.
            if (steps > 0 && steps-- > 0 && body.linearVelocity.y < up)
                body.linearVelocity = new Vector3(body.linearVelocity.x, up, body.linearVelocity.z);
            falling = steps > 0 ? 0 : body.linearVelocity.y;
        }

        public override void Undo() => falling = steps = 0;
    }
}
