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
}
