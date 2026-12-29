using System.Linq;
using System.Reflection;
using GorillaNetworking;
using GorillaTagScripts;
using Newtonsoft.Json.Linq;

namespace QuietAgent.Features
{
    /// <summary>
    /// Joins and leaves rooms the way the in-game computer does, including the game's
    /// room name check, parental permissions and ranked restrictions.
    /// </summary>
    public sealed class Room : Feature
    {
        public override string Id => "room";
        MethodInfo checkAndJoin;
        PropertyInfo limited;
        FieldInfo inStump;

        public override void Probe()
        {
            checkAndJoin = Method(typeof(GorillaComputer), "CheckAutoBanListForRoomName", typeof(string));
            limited = Property(typeof(GorillaComputer), "IsRoomLimitedInRanked");
            inStump = Field(typeof(GorillaComputer), "playerInVirtualStump");
        }

        public override bool Handle(string command, JObject args)
        {
            if (command == "join_room") { Join((string)args["code"]); return true; }
            if (command == "leave_room") { Leave(); return true; }
            return false;
        }

        void Join(string code)
        {
            if (string.IsNullOrEmpty(code) || code.Length > 12 || !code.All(c => (c >= 'A' && c <= 'Z') || (c >= '0' && c <= '9')))
                throw new UserError("Room codes use only letters and numbers, up to 12");
            var computer = GorillaComputer.instance;
            if (computer == null) throw new UserError("The game has not finished loading");
            if (!KIDManager.HasPermissionToUseFeature(EKIDFeatures.Multiplayer) ||
                !KIDManager.HasPermissionToUseFeature(EKIDFeatures.Groups))
                throw new UserError("This account's permissions do not allow joining rooms by code");
            if ((bool)limited.GetValue(computer)) throw new UserError("Room codes are not available in ranked");
            if ((bool)inStump.GetValue(computer)) throw new UserError("Leave the Virtual Stump first");
            if (NetworkSystem.Instance.InRoom && NetworkSystem.Instance.RoomName == code)
                throw new UserError("You are already in that room");
            computer.roomToJoin = code;
            checkAndJoin.Invoke(computer, new object[] { code });
        }

        static void Leave()
        {
            var network = NetworkSystem.Instance;
            if (network == null || !network.InRoom) throw new UserError("You are not in a room");
            var party = FriendshipGroupDetection.Instance;
            if (party != null && party.IsInParty) party.LeaveParty();
            network.ReturnToSinglePlayer();
        }
    }
}
