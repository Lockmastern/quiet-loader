using System.Collections.Generic;
using UnityEngine;

namespace QuietAgent.Modules
{
    /// <summary>Things the modules draw in the game. Only the user sees them.</summary>
    static class Draw
    {
        // The game always has this one, because its texts need it. It draws over walls.
        static Shader Overlay => Shader.Find("GUI/Text Shader") ?? throw new MissingReferenceException("GUI/Text Shader");

        public static Material Material(Color color) => new Material(Overlay) { color = color };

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

        /// <summary>Lines that are reused from frame to frame.</summary>
        public sealed class Lines
        {
            readonly List<LineRenderer> lines = new List<LineRenderer>();
            Material material;
            int used;

            public void Begin() => used = 0;

            public void Add(Color color, float width, bool loop, params Vector3[] points)
            {
                if (material == null) material = Material(Color.white);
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
