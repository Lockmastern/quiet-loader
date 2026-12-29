using System;
using System.Linq;
using Newtonsoft.Json.Linq;
using QuietAgent.Modules;
using UnityEngine;

namespace QuietAgent.Features
{
    /// <summary>Runs the modules. One that fails is switched off without affecting the others.</summary>
    public sealed class ModuleHost : Feature
    {
        public override string Id => "modules";
        readonly Module[] modules;

        public ModuleHost(Action<string> say, params Module[] modules)
        {
            this.modules = modules;
            foreach (var module in modules) module.Say = say;
        }

        public override void Probe()
        {
            foreach (var module in modules) Guard(module, module.Probe);
        }

        /// <summary>
        /// Players in a normal public room did not agree to play with mods, so restricted modules
        /// work only alone, in private rooms and in rooms made for mods.
        /// </summary>
        static bool RestrictedAllowed()
        {
            var network = NetworkSystem.Instance;
            return network == null || !network.InRoom || network.SessionIsPrivate
                || (network.GameModeString ?? "").IndexOf("MODDED", StringComparison.OrdinalIgnoreCase) >= 0;
        }

        public override bool Handle(string command, JObject args)
        {
            if (command != "set_module") return false;
            var id = (string)args["module"];
            var module = modules.FirstOrDefault(m => m.Id == id) ?? throw new UserError("That module does not exist");
            var value = Optional<float>(args, "value");
            if (value.HasValue && module.Unavailable != null) throw new UserError(module.Unavailable);
            if (value.HasValue && module.Max > module.Min) value = Mathf.Clamp(value.Value, module.Min, module.Max);
            bool wasRunning = module.Value.HasValue && !module.Paused;
            module.Value = value;
            module.Paused = module.Restricted && !RestrictedAllowed();
            if (value.HasValue && !module.Paused) Guard(module, () => module.Apply(value.Value));
            else if (wasRunning) Guard(module, module.Undo);
            if (module.Unavailable != null) throw new UserError(module.Unavailable);
            return true;
        }

        void Run(Action<Module, float> action)
        {
            foreach (var module in modules)
                if (module.Value.HasValue && !module.Paused) Guard(module, () => action(module, module.Value.Value));
        }

        public override void EveryFrame()
        {
            bool allowed = RestrictedAllowed();
            foreach (var module in modules)
            {
                bool pause = module.Restricted && !allowed;
                if (pause == module.Paused) continue;
                module.Paused = pause;
                if (pause && module.Value.HasValue) Guard(module, module.Undo);
            }
            Run((module, value) => module.EveryFrame(value));
            Hud.EveryFrame();
        }

        public override void Tick() => Run((module, value) => module.Apply(value));

        public override void EveryPhysicsStep() => Run((module, value) => module.EveryPhysicsStep(value));

        static void Guard(Module module, Action action)
        {
            if (module.Unavailable != null) return;
            try { action(); }
            catch (Exception e)
            {
                module.Unavailable = $"{e.GetType().Name}: {e.Message}";
                bool wasOn = module.Value.HasValue;
                module.Value = null;
                if (wasOn) try { module.Undo(); } catch { /* already reporting the first error */ }
            }
        }

        public override void Report(JObject state) => state["modules"] = new JArray(modules.Select(m => m.Describe()));

        public override void Restore()
        {
            foreach (var module in modules)
            {
                if (!module.Value.HasValue) continue;
                module.Value = null;
                Guard(module, module.Undo);
            }
            Hud.Clear();
        }
    }
}
