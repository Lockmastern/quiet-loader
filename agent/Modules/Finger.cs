using System;
using System.Linq;
using GorillaLocomotion;
using UnityEngine;

namespace QuietAgent.Modules
{
    /// <summary>Where the index fingers point.</summary>
    static class Finger
    {
        // In the controller's own directions: the gorilla's stretched finger points down, not forward.
        static readonly Vector3 Along = new Vector3(-0.09f, -0.95f, 0.29f).normalized;
        /// <summary>From the knuckle to the tip.</summary>
        public const float Length = 0.1f;

        static VRRig owner;
        static readonly Transform[] knuckles = new Transform[2];

        /// <summary>
        /// Starts at the knuckle. The rest of the finger curls with the trigger, which would move
        /// the aim during a click.
        /// </summary>
        public static Ray Aim(GTPlayer player, bool left = false)
        {
            var hand = (left ? player.LeftHand : player.RightHand).controllerTransform;
            var rig = GorillaTagger.Instance != null ? GorillaTagger.Instance.offlineVRRig : null;
            if (rig != null && rig != owner && rig.mainSkin != null)
            {
                owner = rig;
                Transform Bone(string name) => rig.mainSkin.bones.FirstOrDefault(b =>
                    b != null && b.name.StartsWith(name, StringComparison.OrdinalIgnoreCase));
                knuckles[0] = Bone("f_index.01.L");
                knuckles[1] = Bone("f_index.01.R");
            }
            var knuckle = knuckles[left ? 0 : 1];
            // The left hand is a mirror image.
            var along = left ? Vector3.Reflect(Along, Vector3.right) : Along;
            return new Ray(knuckle != null ? knuckle.position : hand.position, hand.TransformDirection(along));
        }
    }
}
