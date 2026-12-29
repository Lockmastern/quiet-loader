using GorillaLocomotion;
using UnityEngine;
using UnityEngine.InputSystem;
using UnityEngine.XR;

namespace QuietAgent.Modules
{
    public abstract class MovementModule : Module
    {
        public override Category Category => Category.Movement;
    }

    public sealed class SpeedBoost : MovementModule
    {
        public override string Id => "speed_boost";
        public override string Name => "Speed boost";
        public override string About => "How hard you push off with your hands";
        public override string Group => "Speed and gravity";
        public override float Min => 100;
        public override float Max => 300;
        public override float Step => 5;
        public override float Default => 130;
        public override string Suffix => "%";
        float? original;

        public override void Apply(float value)
        {
            var player = GTPlayer.Instance;
            if (player == null) return;
            original ??= player.siJumpMultiplier;
            player.siJumpMultiplier = original.Value * value / 100;
        }

        public override void Undo()
        {
            if (original.HasValue && GTPlayer.Instance != null) GTPlayer.Instance.siJumpMultiplier = original.Value;
            original = null;
        }
    }

    public sealed class Gravity : MovementModule
    {
        public override string Id => "gravity";
        public override string Name => "Gravity";
        public override string About => "Lower for long jumps, 100% is normal";
        public override string Group => "Speed and gravity";
        public override float Max => 200;
        public override float Step => 5;
        public override float Default => 50;
        public override string Suffix => "%";

        public override void EveryPhysicsStep(float value)
        {
            var player = GTPlayer.Instance;
            // Flying already cancels all of it.
            if (player == null || Fly.Flying) return;
            player.playerRigidBody.AddForce(Physics.gravity * (value / 100 - 1), ForceMode.Acceleration);
        }

        public override void Undo() { }
    }

    public sealed class Fly : MovementModule
    {
        public override string Id => "fly";
        public override string Name => "Fly";
        public override string About => "VR: hold A to fly where you look. Monitor: WASD, Space, Ctrl, arrows to turn";
        public override string Group => "Flying";
        public override float Min => 2;
        public override float Max => 40;
        public override float Default => 10;
        public override string Suffix => " m/s";

        public static bool Flying { get; private set; }
        static bool Pressed(Key key) => Keyboard.current != null && Application.isFocused && Keyboard.current[key].isPressed;

        public override void EveryFrame(float value)
        {
            float turn = (Pressed(Key.RightArrow) ? 1 : 0) - (Pressed(Key.LeftArrow) ? 1 : 0);
            if (turn != 0 && !XRSettings.isDeviceActive && GTPlayer.Instance != null)
                GTPlayer.Instance.Turn(turn * 120 * Time.deltaTime);
        }

        public override void EveryPhysicsStep(float value)
        {
            var player = GTPlayer.Instance;
            if (player == null) return;
            var head = player.headCollider.transform;
            Vector3 direction;
            if (XRSettings.isDeviceActive)
            {
                var input = ControllerInputPoller.instance;
                Flying = input != null && input.rightControllerPrimaryButton;
                direction = head.forward;
            }
            else
            {
                // On a monitor there is no button to hold, so you hover until you switch it off.
                Flying = true;
                direction = head.forward * ((Pressed(Key.W) ? 1 : 0) - (Pressed(Key.S) ? 1 : 0))
                    + head.right * ((Pressed(Key.D) ? 1 : 0) - (Pressed(Key.A) ? 1 : 0))
                    + Vector3.up * ((Pressed(Key.Space) ? 1 : 0) - (Pressed(Key.LeftCtrl) ? 1 : 0));
            }
            if (!Flying) return;
            var body = player.playerRigidBody;
            body.linearVelocity = direction.normalized * value;
            body.AddForce(-Physics.gravity, ForceMode.Acceleration);
        }

        public override void Undo() => Flying = false;
    }

    public sealed class FlyThroughWalls : MovementModule
    {
        public override string Id => "fly_through_walls";
        public override string Name => "Go through walls";
        public override string About => "Only while you fly, so you do not fall through the ground";
        public override string Group => "Flying";
        LayerMask? hands, body;

        public override void EveryPhysicsStep(float value)
        {
            var player = GTPlayer.Instance;
            if (player == null) return;
            if (!Fly.Flying) { Undo(); return; }
            if (hands.HasValue) return;
            hands = player.locomotionEnabledLayers;
            body = player.playerRigidBody.excludeLayers;
            // Triggers keep working, so the map still loads as you move.
            player.playerRigidBody.excludeLayers = body.Value | hands.Value;
            player.locomotionEnabledLayers = 0;
        }

        public override void Undo()
        {
            var player = GTPlayer.Instance;
            if (hands.HasValue && player != null)
            {
                player.locomotionEnabledLayers = hands.Value;
                player.playerRigidBody.excludeLayers = body.Value;
            }
            hands = body = null;
        }
    }

    public sealed class Platforms : MovementModule
    {
        public override string Id => "platforms";
        public override string Name => "Platforms";
        public override string About => "Hold grip to make a solid block under that hand";
        public override string Group => "Climbing";
        GameObject left, right;

        public override void EveryFrame(float value)
        {
            var player = GTPlayer.Instance;
            var input = ControllerInputPoller.instance;
            if (player == null || input == null) return;
            Hold(ref left, input.leftGrab, player.LeftHand.controllerTransform, player.scale);
            Hold(ref right, input.rightGrab, player.RightHand.controllerTransform, player.scale);
        }

        static void Hold(ref GameObject block, bool held, Transform hand, float scale)
        {
            if (held == (block != null)) return;
            if (!held) { Object.Destroy(block); block = null; return; }
            // Layer 0, the default, is one the hands can push off from.
            block = GameObject.CreatePrimitive(PrimitiveType.Cube);
            block.name = "QuietPlatform";
            block.transform.localScale = new Vector3(0.3f, 0.05f, 0.3f) * scale;
            block.transform.position = hand.position + Vector3.down * 0.12f * scale;
            block.GetComponent<Renderer>().material = Draw.Material(new Color(0.1f, 0.1f, 0.1f));
        }

        public override void Undo()
        {
            if (left != null) Object.Destroy(left);
            if (right != null) Object.Destroy(right);
            left = right = null;
        }
    }

    public sealed class NoTagFreeze : MovementModule
    {
        public override string Id => "no_tag_freeze";
        public override string Name => "Disable tag freeze";
        public override string About => "Keep moving right after you get tagged";
        public override string Group => "Tagging";

        public override void EveryFrame(float value)
        {
            var (tagger, player) = (GorillaTagger.Instance, GTPlayer.Instance);
            if (tagger == null || player == null) return;
            // The game also stops movement for other reasons, which stay in force.
            if (tagger.currentStatus == GorillaTagger.StatusEffect.Frozen) player.disableMovement = false;
        }

        public override void Undo() { }
    }
}
