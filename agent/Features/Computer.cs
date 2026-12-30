using System;
using System.Collections.Generic;
using System.Linq;
using Newtonsoft.Json.Linq;
using UnityEngine;
using GorillaNetworking;
using Photon.Pun;
using QuietAgent.Modules;

namespace QuietAgent.Features
{
    /// <summary>
    /// Mirrors the in-game computer onto the menu's Computer tab, sends key presses to it, and
    /// changes the player's colour. Everything goes through the game's own computer, so a key press
    /// and a colour change save and network exactly as the real keys would.
    /// </summary>
    public sealed class Computer : Feature
    {
        public override string Id => "computer";

        // The keys the game's keyboard actually has. Anything else the app sends (punctuation,
        // left/right) has no in-game key, so it is simply ignored.
        static readonly Dictionary<string, GorillaKeyboardBindings> Keys = Build();

        static Dictionary<string, GorillaKeyboardBindings> Build()
        {
            var map = new Dictionary<string, GorillaKeyboardBindings>(StringComparer.OrdinalIgnoreCase);
            for (char c = 'A'; c <= 'Z'; c++)
                map[c.ToString()] = (GorillaKeyboardBindings)Enum.Parse(typeof(GorillaKeyboardBindings), c.ToString());
            string[] digits = { "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine" };
            for (int i = 0; i < 10; i++)
                map[i.ToString()] = (GorillaKeyboardBindings)Enum.Parse(typeof(GorillaKeyboardBindings), digits[i]);
            map["up"] = GorillaKeyboardBindings.up;
            map["down"] = GorillaKeyboardBindings.down;
            map["enter"] = GorillaKeyboardBindings.enter;
            map["delete"] = GorillaKeyboardBindings.delete;
            map["option1"] = GorillaKeyboardBindings.option1;
            map["option2"] = GorillaKeyboardBindings.option2;
            map["option3"] = GorillaKeyboardBindings.option3;
            map["option4"] = GorillaKeyboardBindings.option4;
            return map;
        }

        public override bool Handle(string command, JObject args)
        {
            if (command == "computer_key")
            {
                var comp = Need();
                string key = ((string)args["key"] ?? "").Trim();
                if (Keys.TryGetValue(key, out var binding)) comp.PressButton(binding);
                return true;
            }
            if (command == "set_color")
            {
                SetColor((float)args["r"], (float)args["g"], (float)args["b"]);
                return true;
            }
            if (command == "set_cycle")
            {
                ColorCycle.Colors = args["colors"].Select(c => new Color((float)c[0], (float)c[1], (float)c[2])).ToArray();
                return true;
            }
            return false;
        }

        /// <summary>
        /// The same steps as the game's own colour picker. GorillaComputer.UpdateColor only remembers
        /// the numbers: saving, recolouring and telling the others are separate.
        /// </summary>
        static void SetColor(float r, float g, float b)
        {
            var computer = Need();
            var tagger = GorillaTagger.Instance;
            if (tagger == null || tagger.offlineVRRig == null) throw new UserError("Your gorilla is not here yet");
            r = Ninth(r);
            g = Ninth(g);
            b = Ninth(b);
            PlayerPrefs.SetFloat("redValue", r);
            PlayerPrefs.SetFloat("greenValue", g);
            PlayerPrefs.SetFloat("blueValue", b);
            tagger.UpdateColor(r, g, b);
            computer.UpdateColor(r, g, b);
            PlayerPrefs.Save();
            var network = NetworkSystem.Instance;
            if (network != null && network.InRoom && tagger.myVRRig != null)
                tagger.myVRRig.SendRPC("RPC_InitializeNoobMaterial", RpcTarget.All, r, g, b);
        }

        /// <summary>The game has ten steps per channel, 0 to 9.</summary>
        static float Ninth(float value) => Mathf.Round(Mathf.Clamp01(value) * 9) / 9;

        static GorillaComputer Need() =>
            GorillaComputer.instance != null ? GorillaComputer.instance : throw new UserError("The game computer is not here yet");

        public override void Report(JObject state)
        {
            var from = GorillaComputer.instance;
            var computer = new JObject { ["present"] = from != null };
            state["computer"] = computer;
            if (from == null) return;
            computer["function"] = from.functionSelectText?.currentText ?? "";
            string screen = from.screenText?.currentText ?? "";
            computer["lines"] = new JArray(screen.Replace("\r", "").Split('\n'));
            var rig = GorillaTagger.Instance != null ? GorillaTagger.Instance.offlineVRRig : null;
            if (rig == null) return;
            var color = ColorCycle.On ? ColorCycle.Own : rig.playerColor;
            computer["color"] = new JArray(color.r, color.g, color.b);
        }
    }
}
