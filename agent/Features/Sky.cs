using System;
using System.Reflection;
using GorillaTagScripts;
using Newtonsoft.Json.Linq;

namespace QuietAgent.Features
{
    /// <summary>
    /// Local time of day and weather. The game broadcasts the current values to joining
    /// players when you are both room host and a subscriber, so the override is lifted then.
    /// </summary>
    public sealed class Sky : Feature
    {
        public override string Id => "sky";
        const string BlockedReason =
            "Paused: you are hosting this room as a subscriber, so the game would share your sky with others.";

        FieldInfo lastSent;
        int? time;
        string weather = "default";
        bool applied, blocked;

        bool originalStatic, originalOverride;
        int originalTime;
        BetterDayNightManager.WeatherType originalWeather;

        public override void Probe() => lastSent = Field(typeof(BetterDayNightManager), "lastSentTimeIndex");

        static bool WouldBroadcast()
        {
            var network = NetworkSystem.Instance;
            return network != null && network.InRoom && network.IsMasterClient && SubscriptionManager.IsLocalSubscribed();
        }

        public override bool Handle(string command, JObject args)
        {
            if (command != "set_time" && command != "set_weather") return false;
            var manager = BetterDayNightManager.instance;
            if (manager == null) throw new UserError("The game has not finished loading");
            int? newTime = time;
            string newWeather = weather;
            if (command == "set_time")
            {
                newTime = Optional<int>(args, "value");
                if (newTime < 0 || newTime >= manager.timeOfDayRange.Length) throw new UserError("That time does not exist");
            }
            else newWeather = (string)args["value"];

            Remove(manager);
            time = newTime;
            weather = newWeather;
            blocked = WouldBroadcast();
            Apply(manager);
            return true;
        }

        // Every frame, so the override is gone before a joining player is handled.
        public override void EveryFrame()
        {
            if (!time.HasValue && weather == "default") return;
            var manager = BetterDayNightManager.instance;
            if (manager == null) return;
            blocked = WouldBroadcast();
            if (blocked) Remove(manager);
            else Apply(manager);
        }

        void Apply(BetterDayNightManager manager)
        {
            if (applied || blocked || (!time.HasValue && weather == "default")) return;
            originalStatic = manager.currentSetting == TimeSettings.Static;
            originalTime = (int)lastSent.GetValue(manager);
            originalOverride = manager.overrideWeather;
            originalWeather = manager.overrideWeatherType;
            applied = true;
            if (time.HasValue) manager.SetTimeOfDay(time.Value, true);
            if (weather == "clear") manager.SetFixedWeather(BetterDayNightManager.WeatherType.None, true);
            else if (weather == "rain") manager.SetFixedWeather(BetterDayNightManager.WeatherType.Raining, true);
        }

        void Remove(BetterDayNightManager manager)
        {
            if (!applied) return;
            applied = false;
            if (time.HasValue)
            {
                if (originalStatic && originalTime >= 0) manager.SetTimeOfDay(originalTime, true);
                else manager.ClearTimeOfDay(true);
            }
            if (weather != "default")
            {
                if (originalOverride) manager.SetFixedWeather(originalWeather, true);
                else manager.ClearFixedWeather(true);
            }
        }

        public override void Report(JObject state)
        {
            state["time"] = time;
            state["weather"] = weather;
            state["sky_blocked"] = blocked && (time.HasValue || weather != "default") ? BlockedReason : null;
            var manager = BetterDayNightManager.instance;
            if (manager == null) return;
            var slots = new JArray();
            var names = manager.dayNightLightmapNames;
            for (int i = 0; i < manager.timeOfDayRange.Length; i++)
                slots.Add(names != null && i < names.Length ? names[i] : $"Time {i + 1}");
            state["time_slots"] = slots;
        }

        public override void Restore()
        {
            var manager = BetterDayNightManager.instance;
            if (manager != null) Remove(manager);
            time = null;
            weather = "default";
        }
    }
}
