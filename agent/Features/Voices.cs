using System;
using System.Collections.Generic;
using System.Reflection;
using Newtonsoft.Json.Linq;
using UnityEngine;

namespace QuietAgent.Features
{
    /// <summary>
    /// Who has a microphone, how loud they are, their color and their platform. Only reads.
    /// Levels go out in their own message, because the state report is too slow for a live bar.
    /// </summary>
    public sealed class Voices : Feature
    {
        const float Interval = 1f / 12;

        readonly Action<JObject> send;
        MethodInfo hasItem;
        PropertyInfo itemsKnown;
        float next;
        string last = "[]";

        public Voices(Action<JObject> send) => this.send = send;

        public override string Id => "voices";

        public override void Probe()
        {
            hasItem = Method(typeof(VRRig), "HasCosmetic", typeof(string));
            itemsKnown = Property(typeof(VRRig), "InitializedCosmetics");
        }

        static RigContainer Find(NetPlayer player)
        {
            var cache = VRRigCache.Instance;
            if (cache == null) return null;
            return player.IsLocal ? cache.localRig : Comfort.Find(player.ActorNumber);
        }

        public override void EveryFrame()
        {
            if (Time.unscaledTime < next) return;
            next = Time.unscaledTime + Interval;
            var levels = new JArray();
            var network = NetworkSystem.Instance;
            if (network != null && network.InRoom)
                foreach (var player in network.AllNetPlayers)
                {
                    if (player == null || player.IsNull) continue;
                    float level = Level(Find(player));
                    if (level > 0) levels.Add(new JArray(player.ActorNumber, level));
                }
            string text = levels.ToString(Newtonsoft.Json.Formatting.None);
            if (text == last) return;
            last = text;
            send(new JObject { ["type"] = "voices", ["levels"] = levels });
        }

        /// <summary>From 0 to 1, in steps of a hundredth.</summary>
        internal static float Level(RigContainer rig)
        {
            if (rig == null || rig.IsMuted) return 0;
            var voice = rig.GetComponent<GorillaSpeakerLoudness>();
            if (voice == null || !voice.IsSpeaking) return 0;
            return Mathf.Round(Mathf.Clamp01(voice.LoudnessNormalized) * 100) / 100;
        }

        public override void Report(JObject state)
        {
            if (!(state["players"] is JArray players)) return;
            var network = NetworkSystem.Instance;
            var byActor = new Dictionary<int, NetPlayer>();
            foreach (var player in network.AllNetPlayers)
                if (player != null && !player.IsNull) byActor[player.ActorNumber] = player;
            foreach (JObject entry in players)
            {
                if (!byActor.TryGetValue((int)entry["actor"], out var player)) continue;
                var rig = Find(player);
                if (rig != null && rig.Rig != null) Describe(entry, rig.Rig, network.GetPlayerPlatform(player));
            }
        }

        internal void Describe(JObject entry, VRRig rig, string platform)
        {
            entry["mic"] = rig.IsMicEnabled;
            Color32 color = rig.playerColor;
            entry["color"] = new JArray((int)color.r, (int)color.g, (int)color.b);
            string known = platform switch { "Steam" => "steam", "PC" => "meta_pc", "Quest" => "quest", _ => null };
            entry["platform"] = known ?? Guess(rig);
            entry["platform_guess"] = known == null;
        }

        /// <summary>Accounts that started on a computer own an item that says so.</summary>
        string Guess(VRRig rig)
        {
            if (!(bool)itemsKnown.GetValue(rig)) return "unknown";
            if (Has(rig, "S. FIRST LOGIN")) return "steam";
            return Has(rig, "FIRST LOGIN") ? "meta_pc" : "quest";
        }

        bool Has(VRRig rig, string item) => (bool)hasItem.Invoke(rig, new object[] { item });
    }
}
