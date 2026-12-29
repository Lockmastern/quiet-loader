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
    public enum Button { Fly, Jetpack, Dash, WallWalk, Grapple, Save, Return, LeftPlatform, RightPlatform, Pull, SwingLeft, SwingRight, Glide, Brake, Rewind }

    /// <summary>
    /// The controller buttons in VR, keys and the mouse on a monitor. Modules get nothing while
    /// the menu is open, so a click in it does not also start something else.
    /// </summary>
    static class Controls
    {
        public static bool MenuOpen { get; set; }
        public static bool VR => XRSettings.isDeviceActive;
        static ControllerInputPoller Hands => ControllerInputPoller.instance;

        public static bool Key(Key key) => Application.isFocused && Keyboard.current != null && Keyboard.current[key].isPressed;
        static bool Mouse(ButtonControl button) => Application.isFocused && button != null && button.isPressed;

        public static bool Held(Button button)
        {
            if (MenuOpen) return false;
            var hands = Hands;
            if (button == Button.LeftPlatform) return hands != null && hands.leftGrab;
            if (button == Button.RightPlatform || button == Button.Pull) return hands != null && hands.rightGrab;
            if (!VR)
                switch (button)
                {
                    case Button.Jetpack: return Key(UnityEngine.InputSystem.Key.Space);
                    case Button.Dash: return Key(UnityEngine.InputSystem.Key.F);
                    case Button.WallWalk: return Key(UnityEngine.InputSystem.Key.G);
                    case Button.Grapple: return Mouse(UnityEngine.InputSystem.Mouse.current?.rightButton);
                    case Button.Save: return Key(UnityEngine.InputSystem.Key.R);
                    case Button.Return: return Key(UnityEngine.InputSystem.Key.T);
                    case Button.SwingRight: return Mouse(UnityEngine.InputSystem.Mouse.current?.rightButton);
                    case Button.Glide: return Key(UnityEngine.InputSystem.Key.LeftShift);
                    case Button.Brake: return Key(UnityEngine.InputSystem.Key.B);
                    case Button.Rewind: return Key(UnityEngine.InputSystem.Key.V);
                    default: return false;
                }
            if (button == Button.Brake) return StickPressed(XRNode.LeftHand);
            if (button == Button.Rewind) return StickPressed(XRNode.RightHand);
            if (hands == null) return false;
            switch (button)
            {
                case Button.Fly: return hands.rightControllerPrimaryButton;
                case Button.Jetpack: return hands.leftControllerPrimaryButton;
                case Button.Dash: return hands.rightControllerSecondaryButton;
                case Button.WallWalk: return hands.leftGrab;
                case Button.Glide: return false; // Glide looks at the arms.
                case Button.SwingRight:
                case Button.Grapple: return hands.rightControllerIndexFloat > 0.5f;
                default: return hands.leftControllerIndexFloat > 0.5f; // Checkpoint tells a hold from a tap.
            }
        }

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
