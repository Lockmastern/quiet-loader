using System.Collections.Generic;
using System.Linq;
using Newtonsoft.Json.Linq;
using UnityEngine;

namespace QuietAgent.Features
{
    /// <summary>Who of the others here is a friend of the user, for the overlays. Only the user sees it.</summary>
    public sealed class Friends : Feature
    {
        public override string Id => "friends";
        /// <summary>Nicknames by player ID. Empty without one.</summary>
        static Dictionary<string, string> names = new Dictionary<string, string>();
        /// <summary>The nickname for each player in the room, or null for those who are no friends.</summary>
        static readonly Dictionary<int, string> here = new Dictionary<int, string>();
        static string room;
        public static Color Color { get; private set; } = Color.white;

        /// <summary>Whether this player is a friend, and the nickname the user gave them.</summary>
        public static bool Is(VRRig rig, out string nickname)
        {
            nickname = null;
            var network = NetworkSystem.Instance;
            if (names.Count == 0 || network == null || rig.Creator == null || rig.Creator.IsNull) return false;
            // The numbers of players start again in every room.
            if (room != network.RoomName)
            {
                room = network.RoomName;
                here.Clear();
            }
            int actor = rig.Creator.ActorNumber;
            if (!here.TryGetValue(actor, out nickname))
            {
                string id = network.GetUserID(rig.Creator);
                if (string.IsNullOrEmpty(id)) return false; // Not known yet.
                here[actor] = nickname = names.TryGetValue(id, out var name) ? name : null;
            }
            return nickname != null;
        }

        public override bool Handle(string command, JObject args)
        {
            if (command != "set_friends") return false;
            var next = new Dictionary<string, string>();
            foreach (var friend in (JArray)args["friends"]) next[(string)friend["id"]] = (string)friend["name"] ?? "";
            var rgb = args["color"].Select(c => Mathf.Clamp01((float)c / 255)).ToArray();
            (names, Color) = (next, new Color(rgb[0], rgb[1], rgb[2]));
            here.Clear();
            return true;
        }

        public override void Restore()
        {
            names = new Dictionary<string, string>();
            here.Clear();
        }
    }
}
