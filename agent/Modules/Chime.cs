using System.Collections.Generic;
using UnityEngine;

namespace QuietAgent.Modules
{
    /// <summary>Short tones made here, so no sound file is needed. Only the user hears them.</summary>
    static class Chime
    {
        const int Rate = 44100;
        static readonly Dictionary<float, AudioClip> clips = new Dictionary<float, AudioClip>();
        static AudioSource source;
        // A sound chosen by the user, played instead of a tone when it is set.
        static AudioClip custom;

        static void Ensure()
        {
            if (source != null) return;
            var host = new GameObject("QuietChime");
            Object.DontDestroyOnLoad(host);
            source = host.AddComponent<AudioSource>();
            source.spatialBlend = 0;
        }

        /// <summary>A sound from the app, as mono samples in -1..1. Null clears it.</summary>
        public static void SetCustom(float[] samples, int rate)
        {
            if (custom != null) Object.Destroy(custom);
            custom = null;
            if (samples == null || samples.Length == 0) return;
            custom = AudioClip.Create("QuietNotice", samples.Length, 1, Mathf.Max(8000, rate), false);
            custom.SetData(samples, 0);
        }

        /// <summary>Plays the user's sound if one is set, and says whether it did.</summary>
        public static bool PlayCustom(float volume)
        {
            if (custom == null) return false;
            Ensure();
            source.PlayOneShot(custom, volume);
            return true;
        }

        /// <summary><paramref name="pitch"/> is in Hertz.</summary>
        public static void Play(float pitch, float volume)
        {
            Ensure();
            if (!clips.TryGetValue(pitch, out var clip) || clip == null)
            {
                var samples = new float[Rate / 4];
                for (int i = 0; i < samples.Length; i++)
                {
                    float at = (float)i / Rate;
                    // Starts softly to avoid a click, then fades out.
                    samples[i] = Mathf.Sin(2 * Mathf.PI * pitch * at) * Mathf.Min(1, at * 200) * Mathf.Exp(-at * 18);
                }
                clips[pitch] = clip = AudioClip.Create("QuietChime", samples.Length, 1, Rate, false);
                clip.SetData(samples, 0);
            }
            source.PlayOneShot(clip, volume);
        }

        public static void Clear()
        {
            if (source != null) Object.Destroy(source.gameObject);
            foreach (var clip in clips.Values)
                if (clip != null) Object.Destroy(clip);
            source = null;
            clips.Clear();
            // The custom sound is kept, so it survives an unload and the next load.
        }
    }
}
