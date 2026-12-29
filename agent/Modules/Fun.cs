using System.Reflection;
using System;
using System.Linq;
using GorillaLocomotion;
using UnityEngine;

namespace QuietAgent.Modules
{
    /// <summary>Silly self effects. They only change your own game.</summary>
    public abstract class FunModule : Module
    {
        public override Category Category => Category.Fun;
        /// <summary>Reads both controllers' speed in your own units, so it works at any size.</summary>
        protected static bool Hands(GTPlayer player, Vector3[] previous, bool[] have, out Vector3 left, out Vector3 right)
        {
            left = right = Vector3.zero;
            float dt = Time.deltaTime;
            var now = new[] { player.LeftHand.controllerTransform, player.RightHand.controllerTransform };
            bool ready = have[0] && have[1] && dt > 0 && player.scale > 0;
            for (int i = 0; i < 2; i++)
            {
                var pos = now[i].position;
                if (ready)
                {
                    var v = (pos - previous[i]) / dt / player.scale;
                    if (i == 0) left = v; else right = v;
                }
                previous[i] = pos;
                have[i] = true;
            }
            return ready;
        }
    }

    public sealed class Punch : FunModule
    {
        public override string Id => "punch";
        public override string Name => "Punch launch";
        public override string About => "VR: throw a fast punch to fly the way you punched";
        public override string Group => "Punch";
        public override float Min => 2;
        public override float Max => 25;
        public override float Default => 9;
        public override string Suffix => " m/s";
        public override bool Restricted => true;

        readonly Vector3[] previous = new Vector3[2];
        readonly bool[] have = new bool[2];
        float cool;

        public override void EveryFrame(float value)
        {
            var player = GTPlayer.Instance;
            if (player == null) return;
            cool -= Time.deltaTime;
            if (!Hands(player, previous, have, out var left, out var right)) return;
            if (cool > 0) return;
            var fastest = left.magnitude > right.magnitude ? left : right;
            // A real swing, not just reaching around.
            if (fastest.magnitude < 6) return;
            player.playerRigidBody.linearVelocity += fastest.normalized * value * player.scale;
            cool = 0.3f;
        }

        public override void Undo()
        {
            have[0] = have[1] = false;
            cool = 0;
        }
    }

    public sealed class RocketJump : FunModule
    {
        public override string Id => "rocket_jump";
        public override string Name => "Rocket jump";
        public override string About => "VR: swing both hands down hard to blast straight up";
        public override string Group => "Punch";
        public override float Min => 4;
        public override float Max => 25;
        public override float Default => 13;
        public override string Suffix => " m/s";
        public override bool Restricted => true;

        readonly Vector3[] previous = new Vector3[2];
        readonly bool[] have = new bool[2];
        float cool;

        public override void EveryFrame(float value)
        {
            var player = GTPlayer.Instance;
            if (player == null) return;
            cool -= Time.deltaTime;
            if (!Hands(player, previous, have, out var left, out var right)) return;
            if (cool > 0) return;
            // Both hands thrown down together.
            if (left.y > -5 || right.y > -5) return;
            var v = player.playerRigidBody.linearVelocity;
            player.playerRigidBody.linearVelocity = new Vector3(v.x, value * player.scale, v.z);
            cool = 0.4f;
        }

        public override void Undo()
        {
            have[0] = have[1] = false;
            cool = 0;
        }
    }

    public sealed class Griddy : FunModule
    {
        public override string Id => "griddy";
        public override string Name => "Griddy";
        public override string About => "Your gorilla busts out the griddy. You see it best";
        public override string Group => "Showing off";

        VRRig owner;
        readonly Transform[] arms = new Transform[2];
        readonly Quaternion[] rest = new Quaternion[2];
        float phase;

        void Find()
        {
            var rig = GorillaTagger.Instance != null ? GorillaTagger.Instance.offlineVRRig : null;
            if (rig == null || rig == owner || rig.mainSkin == null) return;
            owner = rig;
            Transform Bone(string tail) => rig.mainSkin.bones.FirstOrDefault(b =>
                b != null && b.name.IndexOf("forearm", StringComparison.OrdinalIgnoreCase) >= 0
                && b.name.EndsWith(tail, StringComparison.OrdinalIgnoreCase));
            arms[0] = Bone("L");
            arms[1] = Bone("R");
            for (int i = 0; i < 2; i++) if (arms[i] != null) rest[i] = arms[i].localRotation;
        }

        public override void EveryFrame(float value)
        {
            Find();
            phase += Time.deltaTime * 9;
            float swing = Mathf.Sin(phase) * 35;
            for (int i = 0; i < 2; i++)
            {
                if (arms[i] == null) continue;
                // The two arms swing opposite each other, as in the dance.
                float angle = i == 0 ? swing : -swing;
                arms[i].localRotation = rest[i] * Quaternion.Euler(angle, 0, 0);
            }
        }

        public override void Undo()
        {
            for (int i = 0; i < 2; i++) if (arms[i] != null) arms[i].localRotation = rest[i];
            owner = null;
            arms[0] = arms[1] = null;
            phase = 0;
        }
    }

    /// <summary>
    /// Holds your gorilla where it was for everyone else, while you keep moving. The game poses your
    /// rig in VRRig.PostTick and sends that pose to others, so this takes the rig off that list.
    /// </summary>
    public sealed class GhostMonke : FunModule
    {
        public override string Id => "ghost_monke";
        public override string Name => "Ghost monke";
        public override string About => "Freezes your gorilla in place for everyone while you move away";
        public override string Group => "Showing off";
        public override bool Restricted => true;

        const BindingFlags Static = BindingFlags.Static | BindingFlags.Public | BindingFlags.NonPublic;
        static MethodInfo add, remove;
        VRRig rig;
        Vector3 position;
        Quaternion rotation;

        public override void Probe()
        {
            var ticks = typeof(VRRig).Assembly.GetType("TickSystem`1", true).MakeGenericType(typeof(object));
            add = ticks.GetMethod("AddPostTickCallback", Static) ?? throw new MissingMethodException("TickSystem", "AddPostTickCallback");
            remove = ticks.GetMethod("RemovePostTickCallback", Static) ?? throw new MissingMethodException("TickSystem", "RemovePostTickCallback");
        }

        public override void EveryLateFrame(float value)
        {
            var current = GorillaTagger.Instance != null ? GorillaTagger.Instance.offlineVRRig : null;
            if (current == null) { rig = null; return; }
            if (rig != current)
            {
                rig = current;
                position = rig.transform.position;
                rotation = rig.transform.rotation;
                remove.Invoke(null, new object[] { rig });
            }
            // In case the rig hangs under something that moves with you.
            rig.transform.SetPositionAndRotation(position, rotation);
        }

        public override void Undo()
        {
            // A disabled rig puts itself back on the list when the game enables it.
            if (rig != null && rig.isActiveAndEnabled) add.Invoke(null, new object[] { rig });
            rig = null;
        }
    }
}
