using System;
using GorillaLocomotion;
using Photon.Pun;
using UnityEngine;
using Object = UnityEngine.Object;

namespace QuietAgent.Modules
{
    public abstract class OverlayModule : Module
    {
        public override Category Category => Category.Visual;
        public override string Group => "In your view";
    }

    public sealed class Crosshair : OverlayModule
    {
        public override string Id => "crosshair";
        public override string Name => "Crosshair";
        public override string About => "A dot in the middle of the view";
        public override float Min => 1;
        public override float Max => 10;
        public override float Default => 3;
        GameObject dot;
        Material material;

        public override void EveryFrame(float value)
        {
            var camera = Draw.View();
            if (camera == null) return;
            if (dot == null)
            {
                dot = GameObject.CreatePrimitive(PrimitiveType.Quad);
                dot.name = "QuietCrosshair";
                Object.DestroyImmediate(dot.GetComponent<Collider>());
                if (material == null) material = new Material(Draw.Material(Color.white)) { mainTexture = Draw.Disc(), renderQueue = 3900 };
                dot.GetComponent<Renderer>().sharedMaterial = material;
            }
            if (dot.transform.parent != camera.transform) dot.transform.SetParent(camera.transform, false);
            // Far enough away that both eyes see one dot.
            dot.transform.localPosition = new Vector3(0, 0, 5);
            dot.transform.localRotation = Quaternion.identity;
            dot.transform.localScale = Vector3.one * value * 0.01f;
        }

        public override void Undo()
        {
            if (dot != null) Object.Destroy(dot);
            if (material != null) Object.Destroy(material);
            dot = null;
            material = null;
        }
    }

    public sealed class Readout : OverlayModule
    {
        public override string Id => "readout";
        public override string Name => "In-game readout";
        public override string About => "FPS, ping, your speed and the time, in the corner of your view";
        float frame = 1f / 60;

        public override void EveryFrame(float value) => frame = Mathf.Lerp(frame, Time.unscaledDeltaTime, 0.05f);

        public override void Apply(float value)
        {
            var player = GTPlayer.Instance;
            string ping = PhotonNetwork.InRoom ? PhotonNetwork.GetPing() + " ms" : "offline";
            float speed = player != null ? player.playerRigidBody.linearVelocity.magnitude : 0;
            Hud.Line("a", $"{1 / frame:0} FPS\n{ping}\n{speed:0.0} m/s\n{DateTime.Now:t}");
        }

        public override void Undo() => Hud.Line("a", null);
    }

    public sealed class HandTrails : OverlayModule
    {
        public override string Id => "hand_trails";
        public override string Name => "Hand trails";
        public override string About => "Trails in your color behind your hands. Only you see them";
        public override float Min => 1;
        public override float Max => 5;
        public override float Default => 2;
        public override string Suffix => " s";
        readonly TrailRenderer[] trails = new TrailRenderer[2];
        Material material;

        public override void EveryFrame(float value)
        {
            var (player, tagger) = (GTPlayer.Instance, GorillaTagger.Instance);
            if (player == null || tagger == null) return;
            if (material == null) material = Draw.Material(Color.white);
            for (int i = 0; i < 2; i++)
            {
                var hand = i == 0 ? tagger.leftHandTransform : tagger.rightHandTransform;
                var trail = trails[i];
                if (trail == null)
                {
                    var host = new GameObject("QuietTrail");
                    Object.DontDestroyOnLoad(host);
                    host.transform.position = hand.position;
                    trails[i] = trail = host.AddComponent<TrailRenderer>();
                    trail.sharedMaterial = material;
                    trail.minVertexDistance = 0.02f;
                }
                var color = tagger.offlineVRRig.playerColor;
                trail.startColor = new Color(color.r, color.g, color.b, 0.9f);
                trail.endColor = new Color(color.r, color.g, color.b, 0);
                trail.startWidth = 0.05f * player.scale;
                trail.endWidth = 0.01f * player.scale;
                trail.time = value;
                trail.transform.position = hand.position;
            }
        }

        public override void Undo()
        {
            for (int i = 0; i < 2; i++)
            {
                if (trails[i] != null) Object.Destroy(trails[i].gameObject);
                trails[i] = null;
            }
            if (material != null) Object.Destroy(material);
            material = null;
        }
    }
}
