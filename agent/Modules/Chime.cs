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

        /// <summary><paramref name="pitch"/> is in Hertz.</summary>
        public static void Play(float pitch, float volume)
        {
            if (source == null)
            {
                var host = new GameObject("QuietChime");
                Object.DontDestroyOnLoad(host);
                source = host.AddComponent<AudioSource>();
                source.spatialBlend = 0;
            }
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
        }
    }
}
