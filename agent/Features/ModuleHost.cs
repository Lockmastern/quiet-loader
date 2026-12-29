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

        public override bool Handle(string command, JObject args)
        {
            if (command != "set_module") return false;
            var id = (string)args["module"];
            var module = modules.FirstOrDefault(m => m.Id == id) ?? throw new UserError("That module does not exist");
            var value = Optional<float>(args, "value");
            if (value.HasValue && module.Unavailable != null) throw new UserError(module.Unavailable);
            if (value.HasValue && module.Max > module.Min) value = Mathf.Clamp(value.Value, module.Min, module.Max);
            bool wasOn = module.Value.HasValue;
            module.Value = value;
            if (value.HasValue) Guard(module, () => module.Apply(value.Value));
            else if (wasOn) Guard(module, module.Undo);
            if (module.Unavailable != null) throw new UserError(module.Unavailable);
            return true;
        }

        public override void Tick()
        {
            foreach (var module in modules)
                if (module.Value.HasValue) Guard(module, () => module.Apply(module.Value.Value));
        }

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
        }
    }
}
