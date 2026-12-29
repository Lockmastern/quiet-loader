using System;
using System.Collections.Generic;
using System.Linq;
using System.Reflection;
using GorillaGameModes;
using GorillaTagScripts;
using Newtonsoft.Json.Linq;
using UnityEngine;

namespace QuietAgent.Features
{
    /// <summary>
    /// What the master of a room can change for everybody, through the game's own functions. Only
    /// in private rooms, where everyone is there by invitation.
    /// </summary>
    public sealed class Master : Feature
    {
        // Long enough that nobody can be held in place with it.
        const float FreezeAgain = 30;

        public override string Id => "master";
        MethodInfo changeIt, status;
        // RoomSystem and its StatusEffects enum are internal, so they are reached by reflection.
        object frozen, untagged;
        // The rules as the game had them, and which game they were.
        GorillaTagManager changed;
        int originalPlayers;
        float originalCooldown;
        bool timeSet, weatherSet;
        float freezeAt = -FreezeAgain;

        public override void Probe()
        {
            changeIt = Method(typeof(GorillaTagManager), "ChangeCurrentIt", typeof(NetPlayer), typeof(bool));
            var roomSystem = typeof(GorillaTagManager).Assembly.GetType("RoomSystem")
                ?? throw new TypeLoadException("RoomSystem");
            status = roomSystem.GetMethod("SendStatusEffectToPlayer", Any)
                ?? throw new MissingMethodException("RoomSystem", "SendStatusEffectToPlayer");
            var effects = roomSystem.GetNestedType("StatusEffects", Any)
                ?? throw new TypeLoadException("RoomSystem.StatusEffects");
            frozen = Enum.Parse(effects, "FrozenTime");
            untagged = Enum.Parse(effects, "UnTagged");
        }

        static string Blocked()
        {
            var network = NetworkSystem.Instance;
            if (network == null || !network.InRoom) return "You are not in a room";
            if (!network.SessionIsPrivate) return "Only in private rooms";
            if (!network.IsMasterClient) return "You are not the master of this room" +
                (network.MasterClient != null ? ". " + network.MasterClient.NickName + " is" : "");
            return null;
        }

        static GorillaTagManager Tag => GorillaGameManager.instance as GorillaTagManager;

        static GorillaTagManager NeedTag() => Tag ?? throw new UserError("This game mode has no tagging to control");

        static NetPlayer Player(int actor) =>
            NetworkSystem.Instance.AllNetPlayers.FirstOrDefault(p => p.ActorNumber == actor) ?? throw new UserError("That player is gone");

        void Status(object effect, NetPlayer player) => status.Invoke(null, new[] { effect, player });

        public override bool Handle(string command, JObject args)
        {
            if (!command.StartsWith("master_")) return false;
            var blocked = Blocked();
            if (blocked != null) throw new UserError(blocked);
            switch (command)
            {
                case "master_tag": TagPlayer(Player((int)args["actor"]), (string)args["kind"]); return true;
                case "master_round":
                    var game = NeedTag();
                    game.ResetGame();
                    game.UpdateState();
                    return true;
                case "master_tag_all": TagEveryone(); return true;
                case "master_freeze":
                    if (Time.unscaledTime < freezeAt + FreezeAgain) throw new UserError("Wait a little before freezing again");
                    freezeAt = Time.unscaledTime;
                    foreach (var player in NetworkSystem.Instance.AllNetPlayers)
                        if (!player.IsLocal) Status(frozen, player);
                    return true;
                case "master_rules": Rules((int)args["players"], (float)args["cooldown"]); return true;
                case "master_time": SetTime(Optional<int>(args, "value")); return true;
                case "master_weather": SetWeather((string)args["value"]); return true;
                default: return false;
            }
        }

        void TagPlayer(NetPlayer player, string kind)
        {
            var game = NeedTag();
            if (kind == "it")
            {
                if (!game.isCurrentlyTag) throw new UserError("\"It\" is for small games. Use Infect");
                changeIt.Invoke(game, new object[] { player, true });
            }
            else if (game.isCurrentlyTag) throw new UserError("Infection needs more players. Use Make it");
            else if (kind == "infect")
            {
                if (!game.currentInfected.Contains(player)) game.AddInfectedPlayer(player);
            }
            else if (game.currentInfected.Remove(player)) Status(untagged, player);
        }

        void TagEveryone()
        {
            // Its own check: this one reaches everybody at once, so only people who were invited.
            if (!NetworkSystem.Instance.SessionIsPrivate) throw new UserError("Only in private rooms");
            var game = NeedTag();
            if (game.isCurrentlyTag) throw new UserError("\"Tag everyone\" is for infection games, not a single \"it\"");
            foreach (var player in NetworkSystem.Instance.AllNetPlayers)
                if (!player.IsLocal && !game.currentInfected.Contains(player)) game.AddInfectedPlayer(player);
        }

        void Rules(int players, float cooldown)
        {
            var game = NeedTag();
            if (changed != game)
            {
                RestoreRules();
                (changed, originalPlayers, originalCooldown) = (game, game.infectedModeThreshold, game.tagCoolDown);
            }
            game.infectedModeThreshold = Mathf.Clamp(players, 2, 20);
            game.tagCoolDown = Mathf.Clamp(cooldown, 0.5f, 30);
        }

        void RestoreRules()
        {
            if (changed != null) (changed.infectedModeThreshold, changed.tagCoolDown) = (originalPlayers, originalCooldown);
            changed = null;
        }

        static BetterDayNightManager Sky() =>
            BetterDayNightManager.instance ?? throw new UserError("The game has not finished loading");

        // The game's own master functions. For others they work only with a subscription, so without
        // one the change is made here alone.
        void SetTime(int? value)
        {
            var sky = Sky();
            if (value.HasValue && (value < 0 || value >= sky.timeOfDayRange.Length)) throw new UserError("That time does not exist");
            if (SubscriptionManager.IsLocalSubscribed()) sky.SetTimeOfDayNetworked(value ?? -1);
            else if (value.HasValue) sky.SetTimeOfDay(value.Value, true);
            else sky.ClearTimeOfDay(true);
            timeSet = value.HasValue;
        }

        void SetWeather(string value)
        {
            var sky = Sky();
            var weather = value == "rain" ? BetterDayNightManager.WeatherType.Raining : BetterDayNightManager.WeatherType.None;
            if (value == "default") sky.ClearFixedWeather(true);
            else if (SubscriptionManager.IsLocalSubscribed()) sky.SetFixedWeatherNetworked(weather);
            else sky.SetFixedWeather(weather, true);
            // Others only know clear and rain, not "as the game likes".
            if (value == "default" && SubscriptionManager.IsLocalSubscribed()) sky.SetFixedWeatherNetworked(BetterDayNightManager.WeatherType.None);
            weatherSet = value != "default";
        }

        public override void Report(JObject state)
        {
            var game = Tag;
            var blocked = Blocked();
            state["master"] = new JObject
            {
                ["blocked"] = blocked,
                ["tag_game"] = game != null,
                ["small"] = game != null && game.isCurrentlyTag,
                ["it"] = game != null && game.isCurrentlyTag ? game.currentIt?.ActorNumber : null,
                ["infected"] = new JArray((game != null && !game.isCurrentlyTag ? game.currentInfected : new List<NetPlayer>())
                    .Where(p => p != null).Select(p => p.ActorNumber)),
                ["players_needed"] = game != null ? game.infectedModeThreshold : 4,
                ["cooldown"] = game != null ? game.tagCoolDown : 5,
                ["subscribed"] = SubscriptionManager.IsLocalSubscribed(),
                ["freeze_ready"] = Time.unscaledTime >= freezeAt + FreezeAgain,
            };
        }

        public override void Restore()
        {
            RestoreRules();
            // The sky is only ours to reset while this is still our room.
            if (BetterDayNightManager.instance != null)
            {
                if (timeSet) try { SetTime(null); } catch (UserError) { }
                if (weatherSet) try { SetWeather("default"); } catch (UserError) { }
            }
            timeSet = weatherSet = false;
        }
    }
}
