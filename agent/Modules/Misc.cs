using System.Collections.Generic;
using GorillaLocomotion;
using Photon.Pun;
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
            SayOutside(text);
            Hud.Message("break", text, 10);
        }

        public override void Undo()
        {
            since = null;
            Hud.EndMessage("break");
        }
    }

    public sealed class LagWarning : Module
    {
        const float Quiet = 30;

        public override string Id => "lag_warning";
        public override string Name => "Lag warning";
        public override string About => "Tells you when FPS falls below this, or ping goes above 200 ms";
        public override Category Category => Category.Misc;
        public override string Group => "Reminders";
        public override float Min => 20;
        public override float Max => 120;
        public override float Step => 5;
        public override float Default => 50;
        public override string Suffix => " fps";
        int frames;
        float since, nextFps, nextPing;

        public override void EveryFrame(float value)
        {
            frames++;
            float now = Time.unscaledTime;
            if (since == 0) { (since, frames) = (now, 0); return; }
            if (now - since < 3) return;
            float fps = frames / (now - since);
            (since, frames) = (now, 0);
            // The game slows itself down behind other windows.
            if (fps < value && now > nextFps && Application.isFocused)
            {
                nextFps = now + Quiet;
                Warn($"Low frame rate: {fps:0} FPS");
            }
            int ping = PhotonNetwork.InRoom ? PhotonNetwork.GetPing() : 0;
            if (ping > 200 && now > nextPing)
            {
                nextPing = now + Quiet;
                Warn($"High ping: {ping} ms");
            }
        }

        public override void Undo() => since = nextFps = nextPing = 0;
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
                SayOutside(text);
                Hud.Message("battery" + hand, text, 8);
            }
        }

        public override void Undo() => warned.Clear();
    }

    public sealed class Coordinates : Module
    {
        public override string Id => "coordinates";
        public override string Name => "Coordinates";
        public override string About => "Where you are in the world, in the corner of your view";
        public override Category Category => Category.Misc;
        public override string Group => "Readouts";

        public override void Apply(float value)
        {
            var player = GTPlayer.Instance;
            if (player == null) return;
            var pos = player.headCollider.transform.position;
            Hud.Line("d", $"X {pos.x:0.0}  Y {pos.y:0.0}  Z {pos.z:0.0}");
        }

        public override void Undo() => Hud.Line("d", null);
    }
}
