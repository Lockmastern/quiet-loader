using System;
using System.Collections.Generic;
using Newtonsoft.Json.Linq;
using Reason = GorillaPlayerLineButton.ButtonType;

namespace QuietAgent.Features
{
    /// <summary>
    /// Reports a player to the game's moderators, exactly as the in-game board does. Shares
    /// the board's own record, so a reason is sent once per player per room from either place.
    /// </summary>
    public sealed class Reporting : Feature
    {
        public override string Id => "report";

        static readonly Dictionary<string, Reason> Reasons = new Dictionary<string, Reason>
        {
            ["hate_speech"] = Reason.HateSpeech,
            ["cheating"] = Reason.Cheating,
            ["toxicity"] = Reason.Toxicity,
        };

        public override void Probe()
        {
            Method(typeof(GorillaPlayerScoreboardLine), "ReportPlayer", typeof(string), typeof(Reason), typeof(string));
            Field(typeof(GorillaScoreboardTotalUpdater), "reportDict");
        }

        public override bool Handle(string command, JObject args)
        {
            if (command != "report_player") return false;
            int actor = (int)args["actor"];
            if (!Reasons.TryGetValue((string)args["reason"] ?? "", out var reason)) throw new UserError("Unknown reason");
            var network = NetworkSystem.Instance;
            var player = network != null && network.InRoom
                ? Array.Find(network.AllNetPlayers, p => p != null && !p.IsNull && p.ActorNumber == actor)
                : null;
            if (player == null) throw new UserError("That player has left");
            if (player.IsLocal) throw new UserError("That is you");

            var records = GorillaScoreboardTotalUpdater.instance.reportDict;
            records.TryGetValue(actor, out var record);
            if (Sent(record, reason)) throw new UserError("You already reported this player for that");
            GorillaPlayerScoreboardLine.ReportPlayer(player.UserId, reason, player.SanitizedNickName ?? "");

            record.hateSpeech |= reason == Reason.HateSpeech;
            record.cheating |= reason == Reason.Cheating;
            record.toxicity |= reason == Reason.Toxicity;
            records[actor] = record;
            foreach (var line in GorillaScoreboardTotalUpdater.allScoreboardLines)
            {
                if (line == null || line.playerActorNumber != actor) continue;
                line.reportedHateSpeech |= record.hateSpeech;
                line.reportedCheating |= record.cheating;
                line.reportedToxicity |= record.toxicity;
            }
            return true;
        }

        static bool Sent(GorillaScoreboardTotalUpdater.PlayerReports record, Reason reason) =>
            reason == Reason.HateSpeech ? record.hateSpeech :
            reason == Reason.Cheating ? record.cheating : record.toxicity;

        public override void Report(JObject state)
        {
            if (!(state["players"] is JArray players) || players.Count == 0) return;
            var records = GorillaScoreboardTotalUpdater.instance.reportDict;
            foreach (var player in players)
            {
                if (!records.TryGetValue((int)player["actor"], out var record)) continue;
                var sent = new JArray();
                foreach (var pair in Reasons) if (Sent(record, pair.Value)) sent.Add(pair.Key);
                player["reported"] = sent;
            }
        }
    }
}
