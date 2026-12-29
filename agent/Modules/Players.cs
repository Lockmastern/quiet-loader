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

    public sealed class TagNotices : Module
    {
        public override string Id => "tag_notices";
        public override string Name => "Tell me who gets tagged";
        public override string About => "Shows a message here and adds it to the log";
        public override Category Category => Category.Room;
        public override string Group => "Room tools";
        Dictionary<int, bool> known;
        string room;

        public override void Apply(float value)
        {
            var network = NetworkSystem.Instance;
            if (network == null || !network.InRoom) { known = null; return; }
            var now = new Dictionary<int, bool>();
            var caught = new List<string>();
            foreach (var rig in Draw.OtherPlayers())
            {
                bool tagged = rig.setMatIndex > 0;
                int actor = rig.Creator.ActorNumber;
                now[actor] = tagged;
                if (tagged && known != null && room == network.RoomName && known.TryGetValue(actor, out bool before) && !before)
                    caught.Add(rig.Creator.SanitizedNickName ?? "");
            }
            if (caught.Count > 0) Say(string.Join(", ", caught) + " got tagged");
            known = now;
            room = network.RoomName;
        }

        public override void Undo() => known = null;
    }

    public sealed class HostNotices : Module
    {
        public override string Id => "host_notices";
        public override string Name => "Tell me who becomes master";
        public override string About => "The master client runs the room's game";
        public override Category Category => Category.Room;
        public override string Group => "Room tools";
        int? master;
        string room;

        public override void Apply(float value)
        {
            var network = NetworkSystem.Instance;
            var player = network != null && network.InRoom ? network.MasterClient : null;
            if (player == null || player.IsNull) { master = null; return; }
            if (master.HasValue && room == network.RoomName && master != player.ActorNumber)
                Say(player.IsLocal ? "You are the master client now" : $"{player.SanitizedNickName} is the master client now");
            master = player.ActorNumber;
            room = network.RoomName;
        }

        public override void Undo() => master = null;
    }

    public sealed class VoiceLimiter : Module
    {
        readonly Comfort comfort;
        public VoiceLimiter(Comfort comfort) => this.comfort = comfort;

        public override string Id => "voice_limiter";
        public override string Name => "Loud voice limiter";
        public override string About => "Turns down anyone who gets louder than this";
        public override Category Category => Category.Room;
        public override string Group => "Hearing";
        public override float Min => 10;
        public override float Max => 100;
        public override float Step => 5;
        public override float Default => 50;
        public override string Suffix => "%";

        public override void Apply(float value) => comfort.Loudest = value / 100;
        public override void Undo() => comfort.Loudest = null;
    }

    public sealed class NearbyVoices : Module
    {
        readonly Comfort comfort;
        public NearbyVoices(Comfort comfort) => this.comfort = comfort;

        public override string Id => "nearby_voices";
        public override string Name => "Only hear nearby players";
        public override string About => "Silent beyond this distance";
        public override Category Category => Category.Room;
        public override string Group => "Hearing";
        public override float Min => 3;
        public override float Max => 40;
        public override float Default => 10;
        public override string Suffix => " m";

        public override void Apply(float value) => comfort.Farthest = value;
        public override void Undo() => comfort.Farthest = null;
    }
}
