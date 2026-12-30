using System.Collections.Generic;
using System.Reflection;
using GorillaLocomotion;
using UnityEngine;
using UnityEngine.InputSystem;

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
        /// <summary>What is left of the game's own gravity.</summary>
        public static float Share { get; private set; } = 1;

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
            Share = value / 100;
            var player = GTPlayer.Instance;
            // Flying already cancels all of it.
            if (player == null || Fly.Flying) return;
            player.playerRigidBody.AddForce(Physics.gravity * (value / 100 - 1), ForceMode.Acceleration);
        }

        public override void Undo() => Share = 1;
    }

    public sealed class SlowFall : MovementModule
    {
        public override string Id => "slow_fall";
        public override string Name => "Slow fall";
        public override string About => "The fastest you can fall";
        public override string Group => "Speed and gravity";
        public override float Min => 1;
        public override float Max => 20;
        public override float Default => 3;
        public override string Suffix => " m/s";

        public override void EveryPhysicsStep(float value)
        {
            var player = GTPlayer.Instance;
            if (player == null || Fly.Flying) return;
            var speed = player.playerRigidBody.linearVelocity;
            if (speed.y >= -value) return;
            speed.y = -value;
            player.playerRigidBody.linearVelocity = speed;
        }

        public override void Undo() { }
    }

    public sealed class Swim : MovementModule
    {
        public override string Id => "swim";
        public override string Name => "Swim in air";
        public override string About => "Moves you as if you were under water, everywhere";
        public override string Group => "Flying";

        public override void Apply(float value)
        {
            if (GTPlayer.Instance != null) GTPlayer.Instance.forcedUnderwater = true;
        }

        public override void Undo()
        {
            if (GTPlayer.Instance != null) GTPlayer.Instance.forcedUnderwater = false;
        }
    }

    public sealed class LongArms : MovementModule
    {
        const BindingFlags Any = BindingFlags.Instance | BindingFlags.Public | BindingFlags.NonPublic;
        static readonly FieldInfo Offset = typeof(GTPlayer.HandState).GetField("handOffset", Any);
        static readonly FieldInfo[] Hands = { typeof(GTPlayer).GetField("leftHand", Any), typeof(GTPlayer).GetField("rightHand", Any) };

        public override string Id => "long_arms";
        public override string Name => "Long arms";
        public override string About => "How far your hands reach. Put both hands on your head for normal length. VR only";
        public override string Group => "Hands";
        public override float Min => 100;
        public override float Max => 200;
        public override float Step => 5;
        public override float Default => 125;
        public override string Suffix => "%";
        readonly Vector3?[] original = new Vector3?[2];
        float? length;

        public override void Probe()
        {
            if (Offset == null || Hands[0] == null || Hands[1] == null) throw new System.MissingFieldException("GTPlayer", "handOffset");
        }

        public override void EveryFrame(float value)
        {
            var player = GTPlayer.Instance;
            if (player == null || player.scale <= 0) return;
            value = AtHead(player, value);
            length ??= player.MaxArmLengthAllowed;
            player.MaxArmLengthAllowed = length.Value * value / 100;
            var head = player.headCollider.transform.position;
            for (int i = 0; i < 2; i++)
            {
                // The hands are values, not objects, so the changed one has to be put back.
                object hand = Hands[i].GetValue(player);
                original[i] ??= (Vector3)Offset.GetValue(hand);
                var controller = ((GTPlayer.HandState)hand).controllerTransform;
                var extra = (controller.position - head) * (value / 100 - 1) / player.scale;
                Offset.SetValue(hand, original[i].Value + Quaternion.Inverse(controller.rotation) * extra);
                Hands[i].SetValue(player, hand);
            }
        }

        // Both hands on the head bring the value smoothly back to 100, so you are normal again.
        float AtHead(GTPlayer player, float value)
        {
            var head = player.headCollider.transform.position;
            float far = 0;
            foreach (var field in Hands)
            {
                var controller = ((GTPlayer.HandState)field.GetValue(player)).controllerTransform;
                if (controller == null) return value;
                far = Mathf.Max(far, Vector3.Distance(controller.position, head) / player.scale);
            }
            // 0 with both hands at the head, 1 once the farther hand is a head-width away.
            float reach = Mathf.InverseLerp(0.16f, 0.34f, far);
            return 100 + (value - 100) * reach;
        }

        public override void Undo()
        {
            var player = GTPlayer.Instance;
            if (player != null && length.HasValue)
            {
                player.MaxArmLengthAllowed = length.Value;
                for (int i = 0; i < 2; i++)
                {
                    if (!original[i].HasValue) continue;
                    object hand = Hands[i].GetValue(player);
                    Offset.SetValue(hand, original[i].Value);
                    Hands[i].SetValue(player, hand);
                }
            }
            original[0] = original[1] = null;
            length = null;
        }
    }

    public sealed class SurfaceGrip : MovementModule
    {
        public override string Id => "surface_grip";
        public override string Name => "Surface grip";
        public override string About => "How your hands hold on, on every surface";
        public override string Group => "Climbing";
        public override string[] Choices => new[] { "Never slip", "Everything is ice" };
        List<GTPlayer.MaterialData> materials;
        List<GTPlayer.MaterialData> original;
        readonly Dictionary<GorillaSurfaceOverride, float> surfaces = new Dictionary<GorillaSurfaceOverride, float>();
        float next;

        public override void Apply(float value)
        {
            if (Mathf.RoundToInt(value) == 1) { Undo(); return; }
            var player = GTPlayer.Instance;
            if (player == null || Time.unscaledTime < next) return;
            // The materials stay the same, but every area brings its own surfaces.
            next = Time.unscaledTime + 2;
            if (materials == null)
            {
                materials = player.materialData;
                original = new List<GTPlayer.MaterialData>(materials);
                for (int i = 0; i < materials.Count; i++)
                {
                    var material = materials[i];
                    if (material.slidePercent > player.defaultSlideFactor) material.overrideSlidePercent = false;
                    materials[i] = material;
                }
            }
            foreach (var surface in Object.FindObjectsByType<GorillaSurfaceOverride>(FindObjectsSortMode.None))
            {
                if (surface.slidePercentageOverride <= player.defaultSlideFactor) continue;
                surfaces[surface] = surface.slidePercentageOverride;
                surface.slidePercentageOverride = -1;
            }
        }

        public override void EveryFrame(float value)
        {
            if (Mathf.RoundToInt(value) == 1 && GTPlayer.Instance != null) GTPlayer.Instance.SetMaximumSlipThisFrame();
        }

        public override void Undo()
        {
            if (materials != null)
                for (int i = 0; i < materials.Count && i < original.Count; i++) materials[i] = original[i];
            foreach (var pair in surfaces)
                if (pair.Key != null) pair.Key.slidePercentageOverride = pair.Value;
            surfaces.Clear();
            materials = original = null;
            next = 0;
        }
    }

    public sealed class Fly : MovementModule
    {
        public override string Id => "fly";
        public override string Name => "Fly";
        public override string About => Controls.VR ? $"Fly where you look. {Controls.How("Hold", Button.Fly)}" : "WASD, Space, Ctrl, arrows to turn";
        public override string Group => "Flying";
        public override float Min => 2;
        public override float Max => 40;
        public override float Default => 10;
        public override string Suffix => " m/s";

        public static bool Flying { get; private set; }
        static bool Pressed(Key key) => !Controls.MenuOpen && Controls.Key(key);

        public override void EveryFrame(float value)
        {
            float turn = (Pressed(Key.RightArrow) ? 1 : 0) - (Pressed(Key.LeftArrow) ? 1 : 0);
            if (turn != 0 && !Controls.VR && GTPlayer.Instance != null)
                GTPlayer.Instance.Turn(turn * 120 * Time.deltaTime);
        }

        public override void EveryPhysicsStep(float value)
        {
            var player = GTPlayer.Instance;
            if (player == null) return;
            var head = player.headCollider.transform;
            Vector3 direction;
            if (Controls.VR)
            {
                Flying = Controls.Held(Button.Fly);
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
        public override string About => $"A solid block under that hand. {Controls.How("Hold", Button.LeftPlatform, Button.RightPlatform)}";
        public override string Group => "Climbing";
        GameObject left, right;

        public override void EveryFrame(float value)
        {
            var player = GTPlayer.Instance;
            if (player == null) return;
            Hold(ref left, Free(Button.LeftPlatform), player.LeftHand.controllerTransform, player.scale);
            Hold(ref right, Free(Button.RightPlatform), player.RightHand.controllerTransform, player.scale);
        }

        static bool Free(Button button) => !(PullMod.On && Controls.Same(Button.Pull, button)) && Controls.Held(button);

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
