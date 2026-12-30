using System;
using System.Collections;
using System.Collections.Generic;
using System.Linq;
using Newtonsoft.Json.Linq;

namespace QuietAgent.Features
{
    /// <summary>
    /// Looks at other players for signs of mods, the way public checkers do, using only what the
    /// game already shares: their network properties, their cosmetics, and known mod events.
    /// Nothing of theirs is changed. If the user wants others to see the checker, it sets one network
    /// property of yours, "QuietChecker", which anyone in the room can read.
    /// </summary>
    public sealed class Checker : Feature
    {
        public override string Id => "checker";
        readonly Action<JObject> send;

        // A network-property key (matched case-insensitively) and what it means. legal = a known,
        // allowed mod (green) rather than a cheat menu (red). Compiled from public knowledge.
        static readonly Dictionary<string, (string title, bool legal)> Signatures =
            new Dictionary<string, (string, bool)>(StringComparer.OrdinalIgnoreCase)
            {
                ["thm"] = ("Top Hat Menu", false),
                ["void"] = ("Void", false),
                ["void_menu_open"] = ("Void", false),
                ["cronos"] = ("Cronos", false),
                ["orbit"] = ("Orbit", false),
                ["vivid"] = ("Vivid", false),
                ["obsidianmc"] = ("Obsidian", false),
                ["hidden menu"] = ("Hidden", false),
                ["elux"] = ("Elux", false),
                ["silliness"] = ("Silliness", false),
                ["untitled"] = ("Untitled", false),
                ["chud menu"] = ("Chud Menu", false),
                ["oblivionuser"] = ("Oblivion", false),
                ["eyerock reborn"] = ("Eyerock", false),
                ["instelschecker"] = ("Instel's Checker", true),
                [Advert] = ("Quiet Loader", true),
                ["bark"] = ("Bark", true),
                ["grate"] = ("Grate", true),
                ["monkephone"] = ("Monke Phone", true),
                ["gorillawatch"] = ("Gorilla Watch", true),
                ["custommaterial"] = ("Custom Cosmetics", true),
            };

        const byte ConsoleEvent = 68;
        const string Advert = "QuietChecker";
        readonly HashSet<int> consoleUsers = new HashSet<int>();
        string room;
        bool subscribed, advertise, advertised;
        /// <summary>The user's own list, which wins over the one above. Null is never shown.</summary>
        Dictionary<string, (string title, bool legal)?> own = new Dictionary<string, (string, bool)?>();

        public Checker(Action<JObject> send) => this.send = send;

        void OnEvent(byte code, object data, int source)
        {
            if (code == ConsoleEvent) consoleUsers.Add(source);
        }

        public override void Tick()
        {
            var network = NetworkSystem.Instance;
            if (network == null) return;
            // The game may not have been ready when the agent started, so subscribe once it is.
            if (!subscribed) { network.OnRaiseEvent += OnEvent; subscribed = true; }
            // Forget console users and advertise again when the room changes.
            string now = network.InRoom ? network.RoomName : null;
            if (now != room) { room = now; consoleUsers.Clear(); advertised = false; }
            if (now != null && advertise && !advertised) { Advertise(true); advertised = true; }
        }

        // Let other checkers know one is here, as public ones do, so they can show it too. Null takes it away.
        static void Advertise(bool on)
        {
            try
            {
                var me = NetworkSystem.Instance.LocalPlayer?.GetPlayerRef();
                me?.SetCustomProperties(new ExitGames.Client.Photon.Hashtable { { Advert, on ? (object)true : null } });
            }
            catch { /* advertising is optional */ }
        }

        public override bool Handle(string command, JObject args)
        {
            if (command == "set_checks")
            {
                var list = new Dictionary<string, (string, bool)?>(StringComparer.OrdinalIgnoreCase);
                foreach (JObject item in (JArray)args["list"])
                    list[(string)item["key"]] = (string)item["kind"] == "ignore" ? ((string, bool)?)null
                        : ((string)item["name"], (string)item["kind"] == "mod");
                own = list;
                bool before = advertise;
                advertise = (bool)args["advertise"];
                if (before && !advertise) { Advertise(false); advertised = false; }
                return true;
            }
            if (command == "check") { Check(Find((int)args["actor"])); return true; }
            if (command == "check_all")
            {
                var network = NetworkSystem.Instance;
                if (network == null || !network.InRoom) throw new UserError("You are not in a room");
                foreach (var p in network.AllNetPlayers.Where(p => p != null && !p.IsNull && !p.IsLocal)) Check(p);
                return true;
            }
            return false;
        }

        static NetPlayer Find(int actor) =>
            NetworkSystem.Instance?.AllNetPlayers.FirstOrDefault(p => p != null && p.ActorNumber == actor)
            ?? throw new UserError("That player is gone");

        void Check(NetPlayer player)
        {
            var findings = new List<(string name, bool legal)>();
            void Add(string name, bool legal)
            {
                if (!findings.Any(f => f.name == name)) findings.Add((name, legal));
            }

            // 1. Network properties with a known mod signature.
            try
            {
                var props = player.GetPlayerRef()?.CustomProperties;
                if (props != null)
                    foreach (var key in props.Keys)
                    {
                        if (key == null) continue;
                        if (own.TryGetValue(key.ToString(), out var mine)) { if (mine is var (title, legal)) Add(title, legal); }
                        else if (Signatures.TryGetValue(key.ToString(), out var sig)) Add(sig.title, sig.legal);
                    }
            }
            catch { /* some players hide their properties */ }

            // 2. Cosmetics the game itself would not allow.
            try
            {
                var rig = GorillaGameManager.instance != null ? GorillaGameManager.instance.FindPlayerVRRig(player) : null;
                if (rig != null && Illegitimate(rig)) Add("Illegitimate cosmetics", false);
            }
            catch { /* the rig may not have loaded */ }

            // 3. A known mod event.
            if (consoleUsers.Contains(player.ActorNumber)) Add("Console", false);

            send(new JObject
            {
                ["type"] = "checked",
                ["actor"] = player.ActorNumber,
                ["findings"] = new JArray(findings.Select(f => new JObject { ["name"] = f.name, ["legal"] = f.legal })),
            });
        }

        static bool Illegitimate(VRRig rig)
        {
            var items = rig.cosmeticSet.items;
            if (items == null) return false;
            foreach (var item in items)
            {
                if (item.isNullItem) continue;
                if (!rig.IsItemAllowed(item.itemName)) return true;
            }
            return false;
        }

        public override void Restore()
        {
            var network = NetworkSystem.Instance;
            if (network != null && subscribed) network.OnRaiseEvent -= OnEvent;
            if (advertised) Advertise(false);
            subscribed = advertise = advertised = false;
            consoleUsers.Clear();
        }
    }
}
