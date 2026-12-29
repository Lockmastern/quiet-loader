using System.Collections.Generic;
using Newtonsoft.Json.Linq;
using QuietAgent.Modules;
using TMPro;
using UnityEngine;

namespace QuietAgent.Features
{
    /// <summary>Small cards in a corner of the view. The app decides what they say, so it can hide names.</summary>
    public sealed class Notifications : Feature
    {
        const int Most = 5;
        const float Width = 0.7f, Gap = 0.014f, Margin = 0.022f, Edge = 0.009f, Slide = 0.2f, Fade = 0.4f;
        static readonly Color Back = new Color(0.07f, 0.08f, 0.1f, 0.88f);

        sealed class Card
        {
            public string Text;
            public Color Color;
            public int Times = 1;
            public float Since, Until;
            public float? Y;
            public TextMeshPro Label;
        }

        readonly List<Card> cards = new List<Card>();
        readonly Sprites backs = new Sprites(3950), edges = new Sprites(3951);
        int corner;

        public override string Id => "notifications";

        public override bool Handle(string command, JObject args)
        {
            if (command == "notification_sound") { SetSound((string)args["pcm"], (int)args["rate"]); return true; }
            if (command != "notify") return false;
            corner = Mathf.Clamp((int)args["corner"], 0, 3);
            string text = (string)args["text"];
            float now = Time.unscaledTime, until = now + Mathf.Clamp((float)args["seconds"], 1, 30);
            var color = ColorOf((string)args["kind"]);
            var card = cards.Find(c => c.Text == text && c.Color == color);
            if (card != null)
            {
                card.Times++;
                card.Until = until;
            }
            else
            {
                cards.Add(new Card { Text = text, Color = color, Since = now, Until = until });
                if (cards.Count > Most) Remove(cards[0]);
            }
            float volume = Mathf.Clamp01((float)args["volume"]);
            // The user's own sound if they chose one, else a tone.
            if (volume > 0 && !Chime.PlayCustom(volume * 0.6f))
                Chime.Play((string)args["kind"] == "error" ? 330 : 880, volume * 0.3f);
            return true;
        }

        // A notification sound from the app: base64 16-bit little-endian mono samples, or empty to clear.
        static void SetSound(string pcm, int rate)
        {
            if (string.IsNullOrEmpty(pcm)) { Chime.SetCustom(null, rate); return; }
            var bytes = System.Convert.FromBase64String(pcm);
            var samples = new float[bytes.Length / 2];
            for (int i = 0; i < samples.Length; i++)
                samples[i] = (short)(bytes[2 * i] | (bytes[2 * i + 1] << 8)) / 32768f;
            Chime.SetCustom(samples, rate);
        }

        static Color ColorOf(string kind) => kind switch
        {
            "on" => new Color(0.25f, 0.85f, 0.4f),
            "off" => new Color(0.6f, 0.62f, 0.66f),
            "warning" => new Color(1f, 0.6f, 0.1f),
            "error" => new Color(1f, 0.28f, 0.25f),
            _ => new Color(0.3f, 0.6f, 1f),
        };

        void Remove(Card card)
        {
            if (card.Label != null) Object.Destroy(card.Label.gameObject);
            cards.Remove(card);
        }

        public override void EveryFrame()
        {
            float now = Time.unscaledTime;
            foreach (var old in cards.FindAll(c => c.Until < now)) Remove(old);
            backs.Begin();
            edges.Begin();
            var camera = cards.Count > 0 ? Draw.View() : null;
            if (camera != null)
            {
                bool top = corner < 2, right = corner % 2 == 0;
                var start = Sprites.Corner(camera, right ? 1 : -1, top ? 1 : -1);
                // The readout and the timers are in this corner.
                if (!top && !right) start.y += Hud.CornerHeight;
                if (!top && right) start.y += Radar.CornerHeight(camera);
                float y = start.y;
                // The newest is the closest to the corner.
                for (int i = cards.Count - 1; i >= 0; i--)
                {
                    var card = cards[i];
                    Label(card, camera);
                    float height = card.Label.rectTransform.sizeDelta.y + Margin * 1.4f;
                    float want = top ? y - height / 2 : y + height / 2;
                    y += (height + Gap) * (top ? -1 : 1);
                    card.Y = Mathf.Lerp(card.Y ?? want, want, 1 - Mathf.Exp(-Time.unscaledDeltaTime * 14));
                    float seen = Mathf.Min(Mathf.Clamp01((now - card.Since) / Slide), Mathf.Clamp01((card.Until - now) / Fade));
                    float x = start.x + (Width / 2 - (1 - seen) * 0.12f) * (right ? -1 : 1);
                    Color back = Back, edge = card.Color;
                    back.a *= seen;
                    edge.a = seen;
                    backs.Add(camera, back, new Vector2(x, card.Y.Value), new Vector2(Width, height));
                    edges.Add(camera, edge, new Vector2(x - Width / 2 + Edge / 2, card.Y.Value), new Vector2(Edge, height));
                    card.Label.color = new Color(1, 1, 1, seen);
                    card.Label.transform.localPosition = new Vector3(x + Edge / 2, card.Y.Value, Sprites.Distance);
                }
            }
            backs.End();
            edges.End();
        }

        static void Label(Card card, Camera camera)
        {
            if (card.Label == null)
            {
                card.Label = Hud.Text("QuietNotice", TextAlignmentOptions.Left);
                card.Label.fontMaterial.renderQueue = 3952;
                card.Label.fontSize = 0.46f;
                card.Label.textWrappingMode = TextWrappingModes.Normal;
            }
            var place = card.Label.transform;
            if (place.parent != camera.transform)
            {
                place.SetParent(camera.transform, false);
                place.localRotation = Quaternion.identity;
            }
            string text = card.Times > 1 ? $"{card.Text} (x{card.Times})" : card.Text;
            if (card.Label.text == text) return;
            card.Label.text = text;
            const float width = Width - Edge - Margin * 2;
            card.Label.rectTransform.sizeDelta = new Vector2(width, card.Label.GetPreferredValues(text, width, 10).y);
        }

        public override void Restore()
        {
            foreach (var card in cards.ToArray()) Remove(card);
            backs.Clear();
            edges.Clear();
            Chime.Clear();
        }
    }
}
