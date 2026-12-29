using System;
using System.Collections.Generic;
using System.Threading;
using UnityEngine;
using UnityEngine.Rendering;

namespace QuietAgent
{
    /// <summary>
    /// Entry point called by the injector on a foreign thread. It must not create Unity
    /// objects, so it only hooks render callbacks and lets the main thread do the rest.
    /// </summary>
    public static class Loader
    {
        // Kept in the AppDomain so it holds even if Mono loads a second copy of this DLL.
        const string ActiveKey = "QuietAgent.Active";
        static int started;

        public static void Load()
        {
            var domain = AppDomain.CurrentDomain;
            lock (typeof(AppDomain))
            {
                if (domain.GetData(ActiveKey) != null) return;
                domain.SetData(ActiveKey, "yes");
            }
            Interlocked.Exchange(ref started, 0);
            Application.onBeforeRender += OnBeforeRender;
            RenderPipelineManager.beginContextRendering += OnBeginRendering;
        }

        static void OnBeforeRender() => Start();
        static void OnBeginRendering(ScriptableRenderContext context, List<Camera> cameras) => Start();

        static void Start()
        {
            if (Interlocked.Exchange(ref started, 1) != 0) return;
            Unhook();
            var host = new GameObject("QuietAgent") { hideFlags = HideFlags.HideAndDontSave };
            UnityEngine.Object.DontDestroyOnLoad(host);
            host.AddComponent<Runner>();
        }

        static void Unhook()
        {
            Application.onBeforeRender -= OnBeforeRender;
            RenderPipelineManager.beginContextRendering -= OnBeginRendering;
        }

        /// <summary>Lets a later injection start the agent again.</summary>
        internal static void MarkStopped()
        {
            Unhook();
            AppDomain.CurrentDomain.SetData(ActiveKey, null);
        }
    }
}
