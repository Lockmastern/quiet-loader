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
                return stick.magnitude < 0.2f ? Vector2.zero : stick;
            }
        }

        // What the menu itself uses.
        public static bool MenuButton =>
            VR ? Hands != null && Hands.leftControllerSecondaryButton : Key(UnityEngine.InputSystem.Key.Y);

        public static bool MenuClick =>
            VR ? Hands != null && Hands.rightControllerIndexFloat > 0.5f : Mouse(UnityEngine.InputSystem.Mouse.current?.leftButton);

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
                if (Hands == null) return 0;
                float left = Hands.leftControllerPrimary2DAxis.y, right = Hands.rightControllerPrimary2DAxis.y;
                float stick = Mathf.Abs(left) > Mathf.Abs(right) ? left : right;
                return Mathf.Abs(stick) < 0.3f ? 0 : stick * 15 * Time.unscaledDeltaTime;
            }
        }
    }
}
