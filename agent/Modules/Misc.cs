using System.Collections.Generic;
using UnityEngine;
using UnityEngine.XR;

namespace QuietAgent.Modules
{
    public sealed class BreakReminder : Module
    {
        public override string Id => "break_reminder";
        public override string Name => "Break reminder";
        public override string About => "Tells you in the game when it is time to rest";
        public override Category Category => Category.Misc;
        public override string Group => "Reminders";
        public override float Min => 15;
        public override float Max => 120;
        public override float Step => 15;
        public override float Default => 60;
        public override string Suffix => " min";
        float? since;

        public override void Apply(float value)
        {
            since ??= Time.unscaledTime;
            if (Time.unscaledTime - since < value * 60) return;
            since = Time.unscaledTime;
            string text = $"{value:0} minutes played. Time for a break";
            Say(text);
            Hud.Message("break", text, 10);
        }

        public override void Undo()
        {
            since = null;
            Hud.EndMessage("break");
        }
    }

    public sealed class BatteryWarning : Module
    {
        const float Low = 0.2f;

        public override string Id => "battery_warning";
        public override string Name => "Controller battery warning";
        public override string About => "Below 20%. Only in VR, if the headset reports it";
        public override Category Category => Category.Misc;
        public override string Group => "Reminders";
        readonly HashSet<XRNode> warned = new HashSet<XRNode>();

        public override void Apply(float value)
        {
            if (!XRSettings.isDeviceActive) return;
            foreach (var hand in new[] { XRNode.LeftHand, XRNode.RightHand })
            {
                if (!InputDevices.GetDeviceAtXRNode(hand).TryGetFeatureValue(CommonUsages.batteryLevel, out float level) || level <= 0) continue;
                if (level >= Low + 0.05f) warned.Remove(hand);
                if (level >= Low || !warned.Add(hand)) continue;
                string text = $"{(hand == XRNode.LeftHand ? "Left" : "Right")} controller: {level * 100:0}% battery";
                Say(text);
                Hud.Message("battery" + hand, text, 8);
            }
        }

        public override void Undo() => warned.Clear();
    }
}
