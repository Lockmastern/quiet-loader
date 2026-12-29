using System;
using System.Linq;
using GorillaLocomotion;
using UnityEngine;

namespace QuietAgent.Modules
{
    /// <summary>Where the right index finger points.</summary>
    static class Finger
    {
        // In the controller's own directions: the gorilla's stretched finger points down, not forward.
        static readonly Vector3 Along = new Vector3(-0.09f, -0.95f, 0.29f).normalized;
        /// <summary>From the knuckle to the tip.</summary>
        public const float Length = 0.1f;

        static VRRig owner;
        static Transform knuckle;

        /// <summary>
        /// Starts at the knuckle. The rest of the finger curls with the trigger, which would move
        /// the aim during a click.
        /// </summary>
        public static Ray Aim(GTPlayer player)
        {
            var hand = player.RightHand.controllerTransform;
            var rig = GorillaTagger.Instance != null ? GorillaTagger.Instance.offlineVRRig : null;
            if (rig != null && rig != owner && rig.mainSkin != null)
            {
                owner = rig;
                knuckle = rig.mainSkin.bones.FirstOrDefault(b =>
                    b != null && b.name.StartsWith("f_index.01.R", StringComparison.OrdinalIgnoreCase));
            }
            return new Ray(knuckle != null ? knuckle.position : hand.position, hand.TransformDirection(Along));
        }
    }
}
