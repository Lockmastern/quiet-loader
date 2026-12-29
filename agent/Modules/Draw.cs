using System.Collections.Generic;
using TMPro;
using UnityEngine;
using UnityEngine.Rendering;

namespace QuietAgent.Modules
{
    /// <summary>Things the modules draw in the game. Only the user sees them.</summary>
    static class Draw
    {
        // The game always has this one, because its texts need it. It draws over walls.
        static Shader Overlay => Shader.Find("GUI/Text Shader") ?? throw new MissingReferenceException("GUI/Text Shader");

        public static Material Material(Color color) => new Material(Overlay) { color = color };

        static Texture2D disc;

        /// <summary>A round shape for a flat material.</summary>
        public static Texture2D Disc()
        {
            if (disc != null) return disc;
            const int size = 64;
            var pixels = new Color32[size * size];
            for (int i = 0; i < pixels.Length; i++)
            {
                float x = i % size + 0.5f - size / 2, y = i / size + 0.5f - size / 2;
                pixels[i] = new Color(1, 1, 1, Mathf.Clamp01(size / 2 - 1 - Mathf.Sqrt(x * x + y * y)));
            }
            disc = new Texture2D(size, size, TextureFormat.RGBA32, false) { hideFlags = HideFlags.DontUnloadUnusedAsset };
            disc.SetPixels32(pixels);
            disc.Apply();
            return disc;
        }

        static Texture2D arrow;

        /// <summary>An arrow head that points up.</summary>
        public static Texture2D Arrow()
        {
            if (arrow != null) return arrow;
            const int size = 64;
            var pixels = new Color32[size * size];
            for (int i = 0; i < pixels.Length; i++)
            {
                float x = Mathf.Abs(i % size + 0.5f - size / 2), y = i / size + 0.5f;
                // Cut out at the bottom.
                float inside = Mathf.Min((size - 2 - y) * 0.5f - x, y - 2 - (size / 2 - x) * 0.4f);
                pixels[i] = new Color(1, 1, 1, Mathf.Clamp01(inside));
            }
            arrow = new Texture2D(size, size, TextureFormat.RGBA32, false) { hideFlags = HideFlags.DontUnloadUnusedAsset };
            arrow.SetPixels32(pixels);
            arrow.Apply();
            return arrow;
        }

        /// <summary>Text that shows through walls.</summary>
        public static void OnTop(TextMeshPro text)
        {
            // This makes a copy of the font's material, which goes away together with the text.
            text.fontMaterial.SetFloat("unity_GUIZTestMode", (float)CompareFunction.Always);
            text.fontMaterial.renderQueue = 3900;
        }

        static Camera view;

        /// <summary>The camera whose picture the user sees. On a monitor that is often one over the shoulder.</summary>
        public static Camera View()
        {
            if (Controls.VR) return Camera.main;
            if (view != null && view.isActiveAndEnabled && view.targetTexture == null && Time.frameCount % 30 != 0) return view;
            view = null;
            foreach (var camera in Camera.allCameras)
                if (camera.targetTexture == null && camera.targetDisplay == 0 && (view == null || camera.depth > view.depth)) view = camera;
            return view != null ? view : Camera.main;
        }

        public static readonly Color Tagged = new Color(1f, 0.45f, 0f), Untagged = new Color(0.2f, 1f, 0.3f);

        public static IEnumerable<VRRig> OtherPlayers()
        {
            if (VRRigCache.Instance == null) yield break;
            foreach (var container in VRRigCache.ActiveRigContainers)
            {
                var rig = container != null ? container.Rig : null;
                if (rig != null && !rig.isOfflineVRRig && rig.Creator != null && !rig.Creator.IsNull && !rig.Creator.IsLocal)
                    yield return rig;
            }
        }

        /// <summary>Filled, see-through shapes that are reused from frame to frame.</summary>
        public sealed class Shapes
        {
            readonly PrimitiveType type;
            readonly List<MeshRenderer> shapes = new List<MeshRenderer>();
            readonly MaterialPropertyBlock block = new MaterialPropertyBlock();
            static readonly int ColorId = Shader.PropertyToID("_Color");
            Material material;
            int used;

            public Shapes(PrimitiveType type) => this.type = type;

            public void Begin() => used = 0;

            public void Add(Color color, Vector3 position, Quaternion rotation, Vector3 size)
            {
                if (material == null) material = Material(Color.white);
                if (used == shapes.Count) shapes.Add(null);
                var shape = shapes[used];
                if (shape == null)
                {
                    var host = GameObject.CreatePrimitive(type);
                    host.name = "QuietShape";
                    // At once, so nothing can touch it.
                    Object.DestroyImmediate(host.GetComponent<Collider>());
                    Object.DontDestroyOnLoad(host);
                    shapes[used] = shape = host.GetComponent<MeshRenderer>();
                    shape.sharedMaterial = material;
                    shape.shadowCastingMode = ShadowCastingMode.Off;
                }
                used++;
                shape.enabled = true;
                shape.transform.SetPositionAndRotation(position, rotation);
                shape.transform.localScale = size;
                block.SetColor(ColorId, color);
                shape.SetPropertyBlock(block);
            }

            public void End()
            {
                for (int i = used; i < shapes.Count; i++)
                    if (shapes[i] != null) shapes[i].enabled = false;
            }

            public void Clear()
            {
                foreach (var shape in shapes)
                    if (shape != null) Object.Destroy(shape.gameObject);
                shapes.Clear();
                if (material != null) Object.Destroy(material);
                material = null;
            }
        }

        /// <summary>One text for each player, turned to the camera.</summary>
        public sealed class Labels
        {
            readonly bool throughWalls;
            readonly Dictionary<VRRig, TextMeshPro> texts = new Dictionary<VRRig, TextMeshPro>();
            readonly HashSet<VRRig> seen = new HashSet<VRRig>();

            public Labels(bool throughWalls) => this.throughWalls = throughWalls;

            public void Begin() => seen.Clear();

            public void Add(VRRig rig, string value, float height, Color color, Transform camera)
            {
                seen.Add(rig);
                if (!texts.TryGetValue(rig, out var text) || text == null)
                {
                    var host = new GameObject("QuietName");
                    Object.DontDestroyOnLoad(host);
                    texts[rig] = text = host.AddComponent<TextMeshPro>();
                    if (rig.playerText1 != null) text.font = rig.playerText1.font;
                    text.richText = false;
                    // More lines grow upward, away from the player.
                    text.alignment = TextAlignmentOptions.Bottom;
                    text.rectTransform.pivot = new Vector2(0.5f, 0);
                    text.fontSize = 1.2f;
                    if (throughWalls) OnTop(text);
                }
                text.enabled = true;
                if (text.text != value) text.text = value;
                text.color = color;
                text.transform.localScale = Vector3.one * rig.scaleFactor;
                text.transform.position = rig.transform.position + Vector3.up * height * rig.scaleFactor;
                text.transform.rotation = Quaternion.LookRotation(text.transform.position - camera.position);
            }

            public void End()
            {
                foreach (var pair in texts)
                    if (pair.Value != null) pair.Value.enabled = pair.Key != null && seen.Contains(pair.Key);
            }

            public void Clear()
            {
                foreach (var text in texts.Values)
                    if (text != null) Object.Destroy(text.gameObject);
                texts.Clear();
            }
        }

        /// <summary>Lines that are reused from frame to frame.</summary>
        public sealed class Lines
        {
            readonly List<LineRenderer> lines = new List<LineRenderer>();
            readonly int queue;
            Material material;
            int used;

            /// <summary>Lines with a higher <paramref name="queue"/> cover what comes before.</summary>
            public Lines(int queue = 3000) => this.queue = queue;

            public void Begin() => used = 0;

            public void Add(Color color, float width, bool loop, params Vector3[] points)
            {
                if (material == null) { material = Material(Color.white); material.renderQueue = queue; }
                if (used == lines.Count) lines.Add(null);
                var line = lines[used];
                if (line == null)
                {
                    var host = new GameObject("QuietLine");
                    Object.DontDestroyOnLoad(host);
                    lines[used] = line = host.AddComponent<LineRenderer>();
                    line.sharedMaterial = material;
                }
                used++;
                line.enabled = true;
                line.loop = loop;
                line.startColor = line.endColor = color;
                line.startWidth = line.endWidth = width;
                line.positionCount = points.Length;
                line.SetPositions(points);
            }

            /// <summary>Hides the lines that were not needed this time.</summary>
            public void End()
            {
                for (int i = used; i < lines.Count; i++)
                    if (lines[i] != null) lines[i].enabled = false;
            }

            public void Clear()
            {
                foreach (var line in lines)
                    if (line != null) Object.Destroy(line.gameObject);
                lines.Clear();
                if (material != null) Object.Destroy(material);
                material = null;
            }
        }
    }
}
