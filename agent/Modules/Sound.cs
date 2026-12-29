using System.Collections.Generic;
using System.Reflection;
using UnityEngine;
using UnityEngine.XR;

namespace QuietAgent.Modules
{
    /// <summary>The game's overall volume, which two modules change.</summary>
    static class Loudness
    {
        static float? original;
        static float volume = 1, background = 1;

        public static void SetVolume(float value) { volume = value; Apply(); }
        public static void SetBackground(float value) { background = value; Apply(); }

        static void Apply()
        {
            if (volume == 1 && background == 1)
            {
                if (original.HasValue) AudioListener.volume = original.Value;
                original = null;
                return;
            }
            original ??= AudioListener.volume;
            float want = original.Value * volume * background;
            if (!Mathf.Approximately(AudioListener.volume, want)) AudioListener.volume = want;
        }
    }

    public sealed class GameVolume : Module
    {
        public override string Id => "game_volume";
        public override string Name => "Game volume";
        public override string About => "Everything, voices included";
        public override Category Category => Category.General;
        public override string Group => "Sound";
        public override float Max => 100;
        public override float Step => 5;
        public override float Default => 50;
        public override string Suffix => "%";

        public override void Apply(float value) => Loudness.SetVolume(value / 100);
        public override void Undo() => Loudness.SetVolume(1);
    }

    public sealed class BackgroundMute : Module
    {
        public override string Id => "background_mute";
        public override string Name => "Mute in the background";
        public override string About => "Silent while another window is in front. Not in VR";
        public override Category Category => Category.General;
        public override string Group => "Sound";

        public override void Apply(float value) =>
            Loudness.SetBackground(Application.isFocused || XRSettings.isDeviceActive ? 1 : 0);
        public override void Undo() => Loudness.SetBackground(1);
    }

    public sealed class HandTaps : Module
    {
        static readonly FieldInfo Normal = typeof(GorillaTagger).GetField("cacheHandTapVolume", BindingFlags.Instance | BindingFlags.NonPublic);

        public override string Id => "hand_taps";
        public override string Name => "Quieter hand taps";
        public override string About => "Your own hands on the ground. Others hear them as before";
        public override Category Category => Category.Room;
        public override string Group => "Hearing";
        public override float Max => 100;
        public override float Step => 5;
        public override float Default => 30;
        public override string Suffix => "%";
        float? original;

        public override void Probe()
        {
            if (Normal == null) throw new System.MissingFieldException("GorillaTagger", "cacheHandTapVolume");
        }

        public override void Apply(float value)
        {
            var tagger = GorillaTagger.Instance;
            if (tagger == null) return;
            original ??= tagger.DefaultHandTapVolume;
            Normal.SetValue(tagger, original.Value * value / 100);
        }

        public override void Undo()
        {
            if (original.HasValue && GorillaTagger.Instance != null) Normal.SetValue(GorillaTagger.Instance, original.Value);
            original = null;
        }
    }

    public sealed class MusicVolume : Module
    {
        public override string Id => "music_volume";
        public override string Name => "Music volume";
        public override string About => "Only the game's music";
        public override Category Category => Category.Misc;
        public override string Group => "Sound";
        public override float Max => 100;
        public override float Step => 5;
        public override float Default => 0;
        public override string Suffix => "%";
        readonly HashSet<MusicSource> changed = new HashSet<MusicSource>();
        float next;
        float last = -1;

        public override void Apply(float value)
        {
            // New music only comes with a new area.
            if (value == last && Time.unscaledTime < next) return;
            (last, next) = (value, Time.unscaledTime + 1);
            foreach (var source in Object.FindObjectsByType<MusicSource>(FindObjectsSortMode.None))
            {
                source.SetVolumeOverride(source.DefaultVolume * value / 100);
                changed.Add(source);
            }
        }

        public override void Undo()
        {
            foreach (var source in changed)
                if (source != null) source.UnsetVolumeOverride();
            changed.Clear();
            last = -1;
        }
    }
}
