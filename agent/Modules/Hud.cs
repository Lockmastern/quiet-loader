using System.Collections.Generic;
using System.Linq;
using TMPro;
using UnityEngine;

namespace QuietAgent.Modules
{
    /// <summary>Small text that stays in view: lines at the lower left and messages above the middle.</summary>
    static class Hud
    {
        static readonly SortedDictionary<string, string> lines = new SortedDictionary<string, string>();
        static readonly Dictionary<string, (string Text, float Until)> messages = new Dictionary<string, (string, float)>();
        static TextMeshPro corner, middle;

        /// <summary>Shows a line until it is set to null. Lines are sorted by <paramref name="key"/>.</summary>
        public static void Line(string key, string text)
        {
            if (text == null) lines.Remove(key);
            else lines[key] = text;
        }

        public static void Message(string key, string text, float seconds) => messages[key] = (text, Time.unscaledTime + seconds);
        public static void EndMessage(string key) => messages.Remove(key);

        public static void EveryFrame()
        {
            foreach (var key in messages.Where(m => m.Value.Until < Time.unscaledTime).Select(m => m.Key).ToList()) messages.Remove(key);
            Show(ref corner, string.Join("\n", lines.Values), null, TextAlignmentOptions.BottomLeft, Color.white);
            Show(ref middle, string.Join("\n", messages.Values.Select(m => m.Text)), new Vector3(0, 0.3f, 1.5f), TextAlignmentOptions.Bottom, Draw.Tagged);
        }

        /// <summary>How much room the lines at the lower left take.</summary>
        public static float CornerHeight => lines.Count == 0 ? 0 : (string.Join("\n", lines.Values).Split('\n').Length + 1) * 0.055f;

        /// <summary>Text in the game's font that shows through walls and has yet to be put in place.</summary>
        public static TextMeshPro Text(string name, TextAlignmentOptions alignment)
        {
            var text = new GameObject(name).AddComponent<TextMeshPro>();
            var rig = GorillaTagger.Instance != null ? GorillaTagger.Instance.offlineVRRig : null;
            if (rig != null && rig.playerText1 != null) text.font = rig.playerText1.font;
            text.richText = false; // Player names could contain tags.
            text.alignment = alignment;
            text.fontSize = 0.5f;
            text.textWrappingMode = TextWrappingModes.NoWrap;
            Draw.OnTop(text);
            return text;
        }

        static void Show(ref TextMeshPro text, string value, Vector3? place, TextAlignmentOptions alignment, Color color)
        {
            var camera = value == "" ? null : Draw.View();
            if (camera == null)
            {
                if (text != null) Object.Destroy(text.gameObject);
                text = null;
                return;
            }
            if (text == null)
            {
                text = Text("QuietHud", alignment);
                text.color = color;
                text.rectTransform.sizeDelta = new Vector2(1, 0.4f);
                text.rectTransform.pivot = new Vector2(alignment == TextAlignmentOptions.BottomLeft ? 0 : 0.5f, 0);
            }
            // Attached to the view, so it does not lag behind in VR.
            if (text.transform.parent != camera.transform) text.transform.SetParent(camera.transform, false);
            var corner = Sprites.Corner(camera, -1, -1);
            text.transform.localPosition = place ?? new Vector3(corner.x, corner.y, Sprites.Distance);
            text.transform.localRotation = Quaternion.identity;
            if (text.text != value) text.text = value;
        }

        public static void Clear()
        {
            lines.Clear();
            messages.Clear();
            EveryFrame();
        }
    }
}
