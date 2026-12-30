using System;
using System.Collections.Generic;
using System.Linq;
using Newtonsoft.Json.Linq;
using QuietAgent.Modules;
using UnityEngine;

namespace QuietAgent.Features
{
    /// <summary>
    /// Sets the buttons of modules, finds out which one the user wants, and tells the app when a button
    /// that switches a module is pressed. The app does the switching, so the two never disagree.
    /// </summary>
    public sealed class Keybinds : Feature
    {
        public override string Id => "keybinds";
        const float ListenFor = 15;

        sealed class Toggle
        {
            public string Module;
            public Controls.Bind Key, Hand;
            // Down from the start, so the press that chose the button does not also switch the module.
            public bool Down = true;
        }

        readonly Action<JObject> send;
        List<Toggle> toggles = new List<Toggle>();
        bool listenVr, released;
        float until;

        public Keybinds(Action<JObject> send) => this.send = send;

        public override bool Handle(string command, JObject args)
        {
            if (command == "bind_listen")
            {
                Controls.Listening = (bool)args["on"];
                listenVr = (bool)args["vr"];
                released = false;
                until = Time.unscaledTime + ListenFor;
                return true;
            }
            if (command != "set_binds") return false;
            JObject keys = (JObject)args["keys"], hands = (JObject)args["hands"];
            foreach (var use in Controls.Uses)
            {
                string id = use.Button.ToString();
                use.Reset();
                if (use.Key != null && keys[id] != null) use.OnKeyboard = Controls.Bind.Find(false, (string)keys[id]);
                if (use.Hand != null && hands[id] != null) use.OnController = Controls.Bind.Find(true, (string)hands[id]);
            }
            toggles = ((JObject)args["toggles"]).Properties().Select(p => new Toggle
            {
                Module = p.Name,
                Key = Controls.Bind.Find(false, (string)p.Value["key"]),
                Hand = Controls.Bind.Find(true, (string)p.Value["hand"]),
            }).ToList();
            return true;
        }

        public override void EveryFrame()
        {
            if (Controls.Listening) Listen();
            foreach (var toggle in toggles)
            {
                bool down = (Controls.VR ? toggle.Hand : toggle.Key).Pressed;
                bool press = down && !toggle.Down;
                toggle.Down = down;
                if (press && !Controls.MenuOpen && !Controls.Listening)
                    send(new JObject { ["type"] = "toggle", ["module"] = toggle.Module });
            }
        }

        void Listen()
        {
            var keyboard = UnityEngine.InputSystem.Keyboard.current;
            bool cancel = Time.unscaledTime > until || (Application.isFocused && keyboard != null && keyboard.escapeKey.isPressed);
            string pressed = cancel ? null : Controls.FirstPressed(listenVr);
            // The click that started this has to end first.
            if (!cancel && pressed == null) released = true;
            if (!cancel && (pressed == null || !released)) return;
            Controls.Listening = false;
            foreach (var toggle in toggles) toggle.Down = true;
            send(new JObject { ["type"] = "bound", ["input"] = pressed });
        }

        public override void Report(JObject state) => state["binds"] = new JArray(Controls.Uses.Select(u => new JObject
        {
            ["id"] = u.Button.ToString(), ["module"] = u.Module, ["name"] = u.Text,
            // Null is a side that has no use for a button here.
            ["key"] = u.Key == null ? null : u.OnKeyboard.Name, ["hand"] = u.Hand == null ? null : u.OnController.Name,
        }));

        public override void Restore()
        {
            Controls.Listening = false;
            toggles.Clear();
            foreach (var use in Controls.Uses) use.Reset();
        }
    }
}
