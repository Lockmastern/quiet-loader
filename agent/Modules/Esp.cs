using System.Collections.Generic;
using System.Linq;
using GorillaLocomotion;
using UnityEngine;

namespace QuietAgent.Modules
{
    public abstract class EspModule : Module
    {
        public override Category Category => Category.Visual;
        public override string Group => "ESP";
        /// <summary>Seeing players through walls is an advantage, whichever tab it is in.</summary>
        public override bool Restricted => true;

        protected enum Scheme { Tagged, Own, Distance }
        /// <summary>Set by <see cref="EspColors"/>.</summary>
        protected static Scheme Colors;

        protected static Color ColorOf(VRRig rig)
        {
            // Who is tagged matters more than who is a friend.
            bool tagged = Colors == Scheme.Tagged && rig.setMatIndex > 0;
            if (!tagged && Features.Friends.Is(rig, out _)) return Features.Friends.Color;
            if (Colors == Scheme.Own) return new Color(rig.playerColor.r, rig.playerColor.g, rig.playerColor.b);
            if (Colors == Scheme.Tagged || GTPlayer.Instance == null) return rig.setMatIndex > 0 ? Draw.Tagged : Draw.Untagged;
            // From red, right here, to blue, 40 meters away.
            float share = Vector3.Distance(GTPlayer.Instance.headCollider.transform.position, rig.transform.position) / 40;
            return Color.HSVToRGB(Mathf.Clamp01(share) * 0.62f, 0.9f, 1);
        }
    }

    public sealed class Esp : EspModule
    {
        public override string Id => "esp";
        public override string Name => "ESP";
        public override string About => "Players through walls. Orange is tagged, green is not";
        public override string[] Choices => new[] { "Box", "Skeleton", "Chams", "Hitbox" };

        static readonly string[][] Limbs =
        {
            new[] { "head", "body" },
            new[] { "head", "shoulder_L", "upper_arm_L", "forearm_L", "hand_L" },
            new[] { "head", "shoulder_R", "upper_arm_R", "forearm_R", "hand_R" },
        };

        readonly Draw.Lines lines = new Draw.Lines();
        readonly Draw.Shapes fills = new Draw.Shapes(PrimitiveType.Quad);
        readonly Dictionary<VRRig, Transform[][]> skeletons = new Dictionary<VRRig, Transform[][]>();
        readonly Dictionary<VRRig, Cham> chams = new Dictionary<VRRig, Cham>();
        readonly HashSet<VRRig> seen = new HashSet<VRRig>();
        readonly Dictionary<Mesh, Mesh> plain = new Dictionary<Mesh, Mesh>();

        sealed class Cham
        {
            public SkinnedMeshRenderer Body, Copy;
            public Material Material;
        }

        public override void EveryFrame(float value)
        {
            int type = Mathf.RoundToInt(value);
            seen.Clear();
            lines.Begin();
            fills.Begin();
            var camera = Draw.View();
            if (camera != null)
                foreach (var rig in Draw.OtherPlayers())
                {
                    if (type == 0 || type == 3) Box(rig, camera.transform, type == 3);
                    else if (type == 1) Skeleton(rig, camera.transform);
                    else
                    {
                        seen.Add(rig);
                        Paint(rig);
                    }
                }
            lines.End();
            fills.End();
            // Players who left, or all of them after a change of type.
            foreach (var rig in chams.Keys.Where(r => !seen.Contains(r)).ToList()) Remove(rig);
        }

        static float Width(Transform camera, Vector3 at) => 0.004f * Mathf.Max(1, Vector3.Distance(camera.position, at));

        void Box(VRRig rig, Transform camera, bool filled)
        {
            var middle = rig.transform.position;
            var right = Vector3.Cross(Vector3.up, camera.position - middle).normalized * 0.35f * rig.scaleFactor;
            var up = Vector3.up * 0.5f * rig.scaleFactor;
            lines.Add(ColorOf(rig), Width(camera, middle), true,
                middle - right - up, middle - right + up, middle + right + up, middle + right - up);
            if (!filled || right == Vector3.zero) return;
            var color = ColorOf(rig);
            color.a = 0.35f;
            fills.Add(color, middle, Quaternion.LookRotation(Vector3.Cross(right, up)), new Vector3(right.magnitude * 2, up.magnitude * 2, 1));
        }

        void Skeleton(VRRig rig, Transform camera)
        {
            if (!skeletons.TryGetValue(rig, out var limbs))
            {
                foreach (var gone in skeletons.Keys.Where(r => r == null).ToList()) skeletons.Remove(gone);
                skeletons[rig] = limbs = FindBones(rig);
            }
            float width = Width(camera, rig.transform.position) * 1.6f;
            var head = limbs[0][0];
            // The head's own bone starts at the neck.
            if (head != null) lines.Add(ColorOf(rig), width * 3, false, head.position, head.position + head.up * 0.2f * rig.scaleFactor);
            foreach (var limb in limbs)
                if (limb.All(bone => bone != null))
                    lines.Add(ColorOf(rig), width, false, limb.Select(bone => bone.position).ToArray());
        }

        /// <summary>The game calls its bones "upper_arm.L_new" in the model and "upper_arm_L" in its code.</summary>
        static string PlainName(string name) => name.Replace("_new", "").Replace('.', '_');

        static Transform[][] FindBones(VRRig rig)
        {
            var bones = rig.mainSkin.bones.Where(b => b != null).GroupBy(b => PlainName(b.name)).ToDictionary(g => g.Key, g => g.First());
            if (Limbs.All(limb => limb.All(bones.ContainsKey)))
                return Limbs.Select(limb => limb.Select(name => bones[name]).ToArray()).ToArray();
            // Other names after a game update. These parts are always there.
            return new[]
            {
                new[] { rig.headConstraint, rig.bodyTransform },
                new[] { rig.bodyTransform, rig.leftHandTransform },
                new[] { rig.bodyTransform, rig.rightHandTransform },
            };
        }

        /// <summary>Draws a one-color copy of the body over everything. The game's own body stays as it is.</summary>
        void Paint(VRRig rig)
        {
            var body = rig.bodyRenderer.ActiveBody;
            if (chams.TryGetValue(rig, out var cham) && (cham.Body != body || cham.Copy == null)) Remove(rig);
            if (body == null) return;
            if (!chams.TryGetValue(rig, out cham))
            {
                var host = new GameObject("QuietCham") { layer = body.gameObject.layer };
                host.transform.SetParent(body.transform, false);
                var copy = host.AddComponent<SkinnedMeshRenderer>();
                copy.sharedMesh = Plain(body.sharedMesh);
                copy.bones = body.bones;
                copy.rootBone = body.rootBone;
                copy.localBounds = body.localBounds;
                chams[rig] = cham = new Cham { Body = body, Copy = copy, Material = Draw.Material(Color.white) };
                copy.sharedMaterials = Enumerable.Repeat(cham.Material, copy.sharedMesh.subMeshCount).ToArray();
            }
            cham.Material.color = ColorOf(rig);
        }

        /// <summary>The body has colors of its own that would tint the result, so use a copy without them.</summary>
        Mesh Plain(Mesh mesh)
        {
            if (plain.TryGetValue(mesh, out var copy) && copy != null) return copy;
            copy = Object.Instantiate(mesh);
            copy.colors32 = Enumerable.Repeat(new Color32(255, 255, 255, 255), copy.vertexCount).ToArray();
            return plain[mesh] = copy;
        }

        void Remove(VRRig rig)
        {
            if (chams[rig].Copy != null) Object.Destroy(chams[rig].Copy.gameObject);
            Object.Destroy(chams[rig].Material);
            chams.Remove(rig);
        }

        public override void Undo()
        {
            lines.Clear();
            fills.Clear();
            skeletons.Clear();
            foreach (var rig in chams.Keys.ToList()) Remove(rig);
            foreach (var mesh in plain.Values)
                if (mesh != null) Object.Destroy(mesh);
            plain.Clear();
        }
    }

    public sealed class EspDistance : EspModule
    {
        public override string Id => "esp_distance";
        public override string Name => "Distance";
        public override string About => "How many meters away each player is, through walls";
        readonly Draw.Labels labels = new Draw.Labels(true);

        public override void EveryFrame(float value)
        {
            var camera = Draw.View();
            var player = GTPlayer.Instance;
            if (camera == null || player == null) return;
            labels.Begin();
            foreach (var rig in Draw.OtherPlayers())
            {
                float distance = Vector3.Distance(player.headCollider.transform.position, rig.transform.position);
                labels.Add(rig, Mathf.RoundToInt(distance) + " m", -0.65f, ColorOf(rig), camera.transform);
            }
            labels.End();
        }

        public override void Undo() => labels.Clear();
    }

    public sealed class Tracers : EspModule
    {
        public override string Id => "tracers";
        public override string Name => "Lines to players";
        public override string About => "From your right hand to everyone, through walls";
        readonly Draw.Lines lines = new Draw.Lines();

        public override void EveryFrame(float value)
        {
            lines.Begin();
            var player = GTPlayer.Instance;
            if (player != null)
                foreach (var rig in Draw.OtherPlayers())
                    lines.Add(ColorOf(rig), 0.01f, false,
                        player.RightHand.controllerTransform.position, rig.transform.position);
            lines.End();
        }

        public override void Undo() => lines.Clear();
    }
}
