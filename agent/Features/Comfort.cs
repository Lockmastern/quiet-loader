using System.Collections.Generic;
using Newtonsoft.Json.Linq;
using UnityEngine;

namespace QuietAgent.Features
{
    /// <summary>
    /// Local mute and volume per player. Only the manual mute flag is changed, so mutes
    /// applied by the game (bans, room mutes, automute) always stay in force. Choices last
    /// for the current room.
    /// </summary>
    public sealed class Comfort : Feature
    {
        public override string Id => "comfort";

        sealed class Change
        {
            public bool? Mute;
            public bool OriginalMute;
            // Muted by MuteEveryone and not touched by the user since.
            public bool Automatic;
            // A share of the original volume.
            public float? Volume;
            public AudioSource Source;
            public float OriginalVolume;
            // What the hearing modules leave of it.
            public float Part = 1;
        }

        /// <summary>Voices above this level are turned down. Null while the module is off.</summary>
        internal float? Loudest;
        /// <summary>Voices from farther away are silent.</summary>
        internal float? Farthest;
        /// <summary>How loud everyone is but the player the user looks at.</summary>
        internal float? Others;
        int? focus;
        float focusUntil;

        bool Shaping => Loudest.HasValue || Farthest.HasValue || Others.HasValue;

        /// <summary>Looking away for a moment does not end it.</summary>
        void Focus(Transform head)
        {
            int? best = null;
            float least = 15;
            foreach (var rig in VRRigCache.ActiveRigContainers)
            {
                if (rig == null || rig.Rig == null || rig.Creator == null || rig.Creator.IsNull || rig.Creator.IsLocal) continue;
                float angle = Vector3.Angle(head.forward, rig.Rig.transform.position - head.position);
                if (angle < least) (best, least) = (rig.Creator.ActorNumber, angle);
            }
            if (best.HasValue) (focus, focusUntil) = (best, Time.unscaledTime + 3);
            else if (Time.unscaledTime > focusUntil) focus = null;
        }

        readonly Dictionary<int, Change> changes = new Dictionary<int, Change>();
        string room;

        public override void Probe() => Method(typeof(RigContainer), "SetMuted", typeof(RigContainer.MuteReason), typeof(bool));

        internal static RigContainer Find(int actor)
        {
            var cache = VRRigCache.Instance;
            if (cache == null) return null;
            foreach (var rig in VRRigCache.ActiveRigContainers)
                if (rig != null && rig.Creator != null && rig.Creator.ActorNumber == actor) return rig;
            return null;
        }

        static AudioSource VoiceOf(RigContainer rig)
        {
            var speaker = rig.Voice != null ? rig.Voice.SpeakerInUse : null;
            return speaker != null ? speaker.GetComponent<AudioSource>() : null;
        }

        public override bool Handle(string command, JObject args)
        {
            if (command != "set_mute" && command != "set_volume") return false;
            int actor = (int)args["actor"];
            var rig = Find(actor);
            if (rig == null) throw new UserError("That player has left");
            if (rig.Creator.IsLocal) throw new UserError("That is you");
            if (!changes.TryGetValue(actor, out var change)) changes[actor] = change = new Change();
            if (command == "set_mute")
            {
                if (!change.Mute.HasValue) change.OriginalMute = rig.IsMutedFor(RigContainer.MuteReason.Manual);
                change.Automatic = false;
                change.Mute = (bool)args["value"];
                rig.SetMuted(RigContainer.MuteReason.Manual, change.Mute.Value);
            }
            else
            {
                change.Volume = Mathf.Clamp01((float)args["value"]);
                ApplyVolume(rig, change);
            }
            return true;
        }

        /// <summary>Leaves alone players the user has muted or unmuted.</summary>
        internal void MuteEveryone()
        {
            var cache = VRRigCache.Instance;
            if (cache == null) return;
            foreach (var rig in VRRigCache.ActiveRigContainers)
            {
                if (rig == null || rig.Creator == null || rig.Creator.IsNull || rig.Creator.IsLocal) continue;
                int actor = rig.Creator.ActorNumber;
                if (!changes.TryGetValue(actor, out var change)) changes[actor] = change = new Change();
                if (change.Mute.HasValue) continue;
                change.OriginalMute = rig.IsMutedFor(RigContainer.MuteReason.Manual);
                change.Mute = change.Automatic = true;
                rig.SetMuted(RigContainer.MuteReason.Manual, true);
            }
        }

        internal void UnmuteEveryone()
        {
            foreach (var pair in changes)
            {
                if (!pair.Value.Automatic) continue;
                pair.Value.Automatic = false;
                pair.Value.Mute = null;
                var rig = Find(pair.Key);
                if (rig != null) rig.SetMuted(RigContainer.MuteReason.Manual, pair.Value.OriginalMute);
            }
        }

        /// <summary>Quiet at once, and louder again slowly, so it does not pump between words.</summary>
        internal static float NextPart(float part, float level, float distance, float? loudest, float? farthest, float seconds, float share = 1)
        {
            float want = loudest.HasValue && level > loudest ? loudest.Value / level : 1;
            // Fades over the last meter.
            if (farthest.HasValue) want *= Mathf.Clamp01(farthest.Value + 1 - distance);
            want *= share;
            return want < part ? want : Mathf.MoveTowards(part, want, seconds);
        }

        public override void EveryFrame()
        {
            if (!Shaping) return;
            var head = GorillaLocomotion.GTPlayer.Instance;
            if (head == null || VRRigCache.Instance == null) return;
            if (Others.HasValue) Focus(head.headCollider.transform);
            foreach (var rig in VRRigCache.ActiveRigContainers)
            {
                if (rig == null || rig.Rig == null || rig.Creator == null || rig.Creator.IsNull || rig.Creator.IsLocal) continue;
                int actor = rig.Creator.ActorNumber;
                if (!changes.TryGetValue(actor, out var change)) changes[actor] = change = new Change();
                float distance = Vector3.Distance(rig.Rig.transform.position, head.headCollider.transform.position);
                // With nobody in view, everyone is as loud as before.
                float share = Others.HasValue && focus.HasValue && focus != actor ? Others.Value : 1;
                change.Part = NextPart(change.Part, Voices.Level(rig), distance, Loudest, Farthest, Time.unscaledDeltaTime, share);
                ApplyVolume(rig, change);
            }
        }

        static void ApplyVolume(RigContainer rig, Change change)
        {
            var source = VoiceOf(rig);
            if (source == null || (!change.Volume.HasValue && change.Part == 1 && change.Source == null)) return;
            if (change.Source != source)
            {
                change.Source = source;
                change.OriginalVolume = source.volume;
            }
            float volume = change.OriginalVolume * (change.Volume ?? 1) * change.Part;
            if (!Mathf.Approximately(source.volume, volume)) source.volume = volume;
        }

        public override void Tick()
        {
            if (!Shaping)
                foreach (var change in changes.Values) change.Part = 1;
            var network = NetworkSystem.Instance;
            string current = network != null && network.InRoom ? network.RoomName : null;
            if (current != room)
            {
                // Rigs are reused for other players, so put volumes back before forgetting them.
                foreach (var change in changes.Values) RestoreVolume(change);
                changes.Clear();
                room = current;
            }
            List<int> gone = null;
            foreach (var pair in changes)
            {
                var rig = Find(pair.Key);
                if (rig == null)
                {
                    RestoreVolume(pair.Value);
                    (gone ??= new List<int>()).Add(pair.Key);
                }
                else ApplyVolume(rig, pair.Value);
            }
            if (gone != null) foreach (int actor in gone) changes.Remove(actor);
        }

        static void RestoreVolume(Change change)
        {
            if (change.Source != null) change.Source.volume = change.OriginalVolume;
        }

        public override void Report(JObject state)
        {
            if (!(state["players"] is JArray players)) return;
            foreach (var player in players)
            {
                var rig = (bool)player["local"] ? null : Find((int)player["actor"]);
                if (rig == null) continue;
                changes.TryGetValue(rig.Creator.ActorNumber, out var change);
                player["muted"] = rig.IsMuted;
                player["volume"] = VoiceOf(rig) != null ? change?.Volume ?? 1f : (float?)null;
            }
        }

        public override void Restore()
        {
            foreach (var pair in changes)
            {
                RestoreVolume(pair.Value);
                var rig = Find(pair.Key);
                if (rig != null && pair.Value.Mute.HasValue)
                    rig.SetMuted(RigContainer.MuteReason.Manual, pair.Value.OriginalMute);
            }
            changes.Clear();
        }
    }
}
