using System.Collections.Generic;
using System.Linq;
using QuietAgent.Features;

namespace QuietAgent.Modules
{
    public sealed class MuteEveryone : Module
    {
        readonly Comfort comfort;
        public MuteEveryone(Comfort comfort) => this.comfort = comfort;

        public override string Id => "mute_everyone";
        public override string Name => "Mute everyone";
        public override string About => "New players too. You can still unmute single players above";
        public override Category Category => Category.Room;
        public override string Group => "Room tools";

        public override void Apply(float value)
        {
            if (comfort.Unavailable != null) throw new UserError(comfort.Unavailable);
            comfort.MuteEveryone();
        }
        public override void Undo() => comfort.UnmuteEveryone();
    }

    public sealed class JoinNotices : Module
    {
        public override string Id => "join_notices";
        public override string Name => "Tell me who joins and leaves";
        public override string About => "Shows a message here and adds it to the log";
        public override Category Category => Category.Room;
        public override string Group => "Room tools";
        string room;
        Dictionary<int, string> known;

        public override void Apply(float value)
        {
            var network = NetworkSystem.Instance;
            if (network == null || !network.InRoom) { known = null; return; }
            var now = new Dictionary<int, string>();
            foreach (var player in network.AllNetPlayers)
                if (player != null && !player.IsNull && !player.IsLocal)
                    now[player.ActorNumber] = player.SanitizedNickName ?? "";
            // Nothing to say about the players who were already there.
            if (known != null && room == network.RoomName)
            {
                var joined = now.Where(p => !known.ContainsKey(p.Key)).Select(p => p.Value).ToList();
                var left = known.Where(p => !now.ContainsKey(p.Key)).Select(p => p.Value).ToList();
                if (joined.Count > 0) Say(string.Join(", ", joined) + " joined");
                if (left.Count > 0) Say(string.Join(", ", left) + " left");
            }
            known = now;
            room = network.RoomName;
        }

        public override void Undo() => known = null;
    }
}
