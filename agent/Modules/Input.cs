using System;
using System.Collections.Generic;
using System.Linq;
using System.Text.RegularExpressions;
using UnityEngine;
using UnityEngine.InputSystem;
using UnityEngine.InputSystem.Controls;
using UnityEngine.XR;
using Valve.VR;
using CommonUsages = UnityEngine.XR.CommonUsages;
using InputDevices = UnityEngine.XR.InputDevices;

namespace QuietAgent.Modules
{
    /// <summary>Everything a module can ask for, on the controllers and on a monitor.</summary>
    public enum Button { Fly, Jetpack, Dash, WallWalk, Grapple, Save, Return, LeftPlatform, RightPlatform, Pull, SwingLeft, SwingRight, Glide, Brake, Rewind, RaceStart, RaceFinish, Draw, DrawUndo, DrawClear }

    /// <summary>
    /// The controller buttons in VR, keys and the mouse on a monitor, as set on the Keybinds tab. Modules get nothing while
    /// the menu is open, so a click in it does not also start something else.
    /// </summary>
    static class Controls
    {
        public static bool MenuOpen { get; set; }
        public static bool VR => XRSettings.isDeviceActive;
        static ControllerInputPoller Hands => ControllerInputPoller.instance;

        public static bool Key(Key key) => Application.isFocused && Keyboard.current != null && Keyboard.current[key].isPressed;
        static bool Mouse(ButtonControl button) => Application.isFocused && button != null && button.isPressed;

        /// <summary>While the user picks a button on the Keybinds tab, it should not also do something.</summary>
        public static bool Listening { get; set; }

        /// <summary>What a button is called and what presses it. An empty name is no button.</summary>
        public sealed class Bind
        {
            public string Name { get; }
            readonly Func<bool> read;
            Bind(string name, Func<bool> read) { Name = name; this.read = read; }
            public bool Pressed => read != null && read();
            public static readonly Bind None = new Bind("", null);

            /// <summary>An unknown name counts as no button, for example one from a newer version.</summary>
            public static Bind Find(bool vr, string name)
            {
                if (string.IsNullOrEmpty(name)) return None;
                if (vr) return Controllers.TryGetValue(name, out var button) ? new Bind(name, () => Hands != null && button()) : None;
                if (Mice.TryGetValue(name, out var mouse)) return new Bind(name, () => Mouse(mouse()));
                return Enum.TryParse(name, out Key key) && Keys.Contains(key) && key.ToString() == name ? new Bind(name, () => Key(key)) : None;
            }

            /// <summary>As people say it: "LeftShift" is "Left Shift" and "Digit1" is "1".</summary>
            public string Text => Name.StartsWith("Digit", StringComparison.Ordinal) ? Name.Substring(5)
                : Name.Contains(' ') ? Name : Regex.Replace(Name, "(?<=[a-z])(?=[A-Z0-9])", " ");
        }

        static readonly Dictionary<string, Func<bool>> Controllers = new Dictionary<string, Func<bool>>
        {
            ["A"] = () => Hands.rightControllerPrimaryButton,
            ["B"] = () => Hands.rightControllerSecondaryButton,
            ["X"] = () => Hands.leftControllerPrimaryButton,
            ["Left trigger"] = () => Hands.leftControllerIndexFloat > 0.5f,
            ["Right trigger"] = () => Hands.rightControllerIndexFloat > 0.5f,
            ["Left grip"] = () => Hands.leftGrab,
            ["Right grip"] = () => Hands.rightGrab,
            ["Left stick"] = () => StickPressed(XRNode.LeftHand),
            ["Right stick"] = () => StickPressed(XRNode.RightHand),
        };
        static readonly Dictionary<string, Func<ButtonControl>> Mice = new Dictionary<string, Func<ButtonControl>>
        {
            ["Right mouse"] = () => UnityEngine.InputSystem.Mouse.current?.rightButton,
            ["Middle mouse"] = () => UnityEngine.InputSystem.Mouse.current?.middleButton,
            ["Mouse back"] = () => UnityEngine.InputSystem.Mouse.current?.backButton,
            ["Mouse forward"] = () => UnityEngine.InputSystem.Mouse.current?.forwardButton,
        };
        /// <summary>Y opens the menu, F8 is the panic key and Escape cancels.</summary>
        static readonly HashSet<Key> Keys = new HashSet<Key>(((Key[])Enum.GetValues(typeof(Key))).Where(k =>
            k > UnityEngine.InputSystem.Key.None && k <= UnityEngine.InputSystem.Key.OEM5
            && k != UnityEngine.InputSystem.Key.Y && k != UnityEngine.InputSystem.Key.F8 && k != UnityEngine.InputSystem.Key.Escape));

        /// <summary>Every button that is down now, of those that can be chosen.</summary>
        public static string FirstPressed(bool vr)
        {
            if (vr) return Hands == null ? null : Controllers.FirstOrDefault(c => c.Value()).Key;
            return Mice.FirstOrDefault(m => Mouse(m.Value())).Key ?? (Keyboard.current == null || !Application.isFocused ? null
                : Keys.Where(k => Keyboard.current[k].isPressed).Select(k => k.ToString()).FirstOrDefault());
        }

        /// <summary>Something a module does while a button is down, and the button for it at first.</summary>
        public sealed class Use
        {
            public readonly Button Button;
            public readonly string Module, Text, Key, Hand;
            public Bind OnKeyboard, OnController;
            public Use(Button button, string module, string text, string key, string hand)
            {
                (Button, Module, Text, Key, Hand) = (button, module, text, key, hand);
                Reset();
            }
            public void Reset() => (OnKeyboard, OnController) = (Bind.Find(false, Key), Bind.Find(true, Hand));
        }

        // In the order of the enum. A null is a button that this side has no use for.
        public static readonly Use[] Uses =
        {
            new Use(Button.Fly, "fly", "Fly", null, "A"),
            new Use(Button.Jetpack, "jetpack", "Jetpack", "Space", "X"),
            new Use(Button.Dash, "dash", "Dash", "F", "B"),
            new Use(Button.WallWalk, "wall_walk", "Wall walk", "G", "Left grip"),
            new Use(Button.Grapple, "grapple", "Grappling hook", "Right mouse", "Right trigger"),
            new Use(Button.Save, "checkpoint", "Checkpoint: save", "R", "Left trigger"),
            new Use(Button.Return, "checkpoint", "Checkpoint: return", "T", null),
            new Use(Button.LeftPlatform, "platforms", "Left platform", "", "Left grip"),
            new Use(Button.RightPlatform, "platforms", "Right platform", "", "Right grip"),
            new Use(Button.Pull, "pull_mod", "Pull mod", "", "Right grip"),
            new Use(Button.SwingLeft, "web_swing", "Web swing: left", "", "Left trigger"),
            new Use(Button.SwingRight, "web_swing", "Web swing: right", "Right mouse", "Right trigger"),
            new Use(Button.Glide, "glide", "Glide", "LeftShift", ""),
            new Use(Button.Brake, "air_brake", "Air brake", "B", "Left stick"),
            new Use(Button.Rewind, "rewind", "Rewind", "V", "Right stick"),
            new Use(Button.RaceStart, "race", "Race: set the start", "K", "X"),
            new Use(Button.RaceFinish, "race", "Race: set the finish", "L", "B"),
            new Use(Button.Draw, "air_drawing", "Air drawing: draw", "C", "Right trigger"),
            new Use(Button.DrawUndo, "air_drawing", "Air drawing: undo", "Z", "B"),
            new Use(Button.DrawClear, "air_drawing", "Air drawing: clear", "X", ""),
        };

        static Bind Now(Button button) => VR ? Uses[(int)button].OnController : Uses[(int)button].OnKeyboard;

        public static bool Held(Button button) => !MenuOpen && !Listening && Now(button).Pressed;

        /// <summary>Whether one press does both.</summary>
        public static bool Same(Button a, Button b) => Now(a).Name != "" && Now(a).Name == Now(b).Name;

        /// <summary>For a module's description: "Hold Left grip or Right grip".</summary>
        public static string How(string verb, params Button[] buttons)
        {
            var names = buttons.Where(b => Now(b).Name != "").Select(Name).ToArray();
            return names.Length == 0 ? "Choose a button on the Keybinds tab" : $"{verb} {string.Join(" or ", names)}";
        }

        public static string Name(Button button) => Now(button).Name == "" ? "not set" : Now(button).Text;

        static bool StickPressed(XRNode hand)
        {
            if (InputDevices.GetDeviceAtXRNode(hand).TryGetFeatureValue(CommonUsages.primary2DAxisClick, out bool pressed) && pressed) return true;
            // SteamVR has its own list of buttons, which only exists while it runs.
            if (XRSettings.loadedDeviceName.IndexOf("OpenVR", System.StringComparison.OrdinalIgnoreCase) < 0) return false;
            return hand == XRNode.LeftHand
                ? SteamVR_Actions.gorillaTag_LeftJoystickClick.GetState(SteamVR_Input_Sources.LeftHand)
                : SteamVR_Actions.gorillaTag_RightJoystickClick.GetState(SteamVR_Input_Sources.RightHand);
        }

        /// <summary>The left stick or WASD. Forward is up.</summary>
        public static Vector2 Steer
        {
            get
            {
                if (MenuOpen) return Vector2.zero;
                if (!VR)
                {
                    float Axis(Key more, Key less) => (Key(more) ? 1 : 0) - (Key(less) ? 1 : 0);
                    return Vector2.ClampMagnitude(new Vector2(
                        Axis(UnityEngine.InputSystem.Key.D, UnityEngine.InputSystem.Key.A),
                        Axis(UnityEngine.InputSystem.Key.W, UnityEngine.InputSystem.Key.S)), 1);
                }
                var stick = Hands != null ? Hands.leftControllerPrimary2DAxis : Vector2.zero;
                return stick.magnitude < DeadZone ? Vector2.zero : stick;
            }
        }

        // What the menu itself uses.
        public static bool MenuButton =>
            VR ? Hands != null && Hands.leftControllerSecondaryButton : Key(UnityEngine.InputSystem.Key.Y);

        public static bool MenuClick =>
            VR ? Hands != null && Hands.rightControllerIndexFloat > 0.5f : Mouse(UnityEngine.InputSystem.Mouse.current?.leftButton);

        public static bool StickScrolls { get; set; } = true;
        /// <summary>How far a stick has to move before it counts, up to 1.</summary>
        public static float DeadZone { get; set; } = 0.35f;
        static readonly Stick[] sticks = { new Stick(), new Stick() };

        /// <summary>A worn stick reports a push that nobody makes. What it says when the menu opens is its rest.</summary>
        public static void StartScrolling()
        {
            if (Hands == null) return;
            sticks[0].Start(Hands.leftControllerPrimary2DAxis.y);
            sticks[1].Start(Hands.rightControllerPrimary2DAxis.y);
        }

        /// <summary>One direction of a stick, without its drift.</summary>
        internal sealed class Stick
        {
            // A real push goes further than this, and a thumb never holds this still for so long.
            const float MostDrift = 0.8f, Still = 0.05f, StillFor = 2.5f;
            // Letting go is noticed sooner.
            const float Middle = 0.15f, MiddleFor = 0.3f;
            float rest, last, since;

            public void Start(float now)
            {
                rest = now;
                (last, since) = (now, Time.unscaledTime);
            }

            public float Read(float now)
            {
                if (Mathf.Abs(now - last) > Still) (last, since) = (now, Time.unscaledTime);
                else if (Mathf.Abs(now) < MostDrift && Time.unscaledTime - since > (Mathf.Abs(now) < Middle ? MiddleFor : StillFor)) rest = now;
                return Push(now, rest, DeadZone);
            }

            /// <summary>How far the thumb pushes, from -1 to 1.</summary>
            public static float Push(float now, float rest, float zone)
            {
                float moved = now - rest;
                // Coming back to the middle is not a push the other way.
                if (Mathf.Abs(now) <= zone || moved * now < 0) return 0;
                // A stick that rests near one end has less way to go on that side.
                float way = 1 - rest * Mathf.Sign(moved);
                if (way < 0.05f) return 0;
                zone = Mathf.Min(zone, way * 0.7f);
                return Mathf.Sign(moved) * Mathf.Clamp01((Mathf.Abs(moved) - zone) / (way - zone));
            }
        }

        /// <summary>Steps of a mouse wheel, up is positive.</summary>
        public static float MenuScroll
        {
            get
            {
                if (!VR)
                {
                    var mouse = UnityEngine.InputSystem.Mouse.current;
                    float turned = mouse == null || !Application.isFocused ? 0 : mouse.scroll.ReadValue().y;
                    return turned == 0 ? 0 : Mathf.Sign(turned);
                }
                if (Hands == null || !StickScrolls) return 0;
                float left = sticks[0].Read(Hands.leftControllerPrimary2DAxis.y), right = sticks[1].Read(Hands.rightControllerPrimary2DAxis.y);
                return (Mathf.Abs(left) > Mathf.Abs(right) ? left : right) * 15 * Time.unscaledDeltaTime;
            }
        }
    }
}
