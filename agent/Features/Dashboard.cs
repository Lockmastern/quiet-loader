using System.Linq;
using Newtonsoft.Json.Linq;
using Photon.Pun;
using UnityEngine;
using UnityEngine.XR;

namespace QuietAgent.Features
{
    public sealed class Dashboard : Feature
    {
        public override string Id => "dashboard";
        int frames;
        float elapsed, fps;

        public override void EveryFrame()
        {
            frames++;
            elapsed += Time.unscaledDeltaTime;
            if (elapsed < 0.5f) return;
            fps = frames / elapsed;
            frames = 0;
            elapsed = 0;
        }

        public override void Report(JObject state)
        {
            state["fps"] = fps;
            state["vr"] = XRSettings.isDeviceActive;
            var network = NetworkSystem.Instance;
            bool inRoom = network != null && network.InRoom;
            state["in_room"] = inRoom;
            if (!inRoom) return;
            state["ping"] = PhotonNetwork.GetPing();
            state["room"] = network.RoomName ?? "";
            state["mode"] = ModeName(network);
            state["private"] = network.SessionIsPrivate;
            state["players"] = new JArray(network.AllNetPlayers
                .Where(p => p != null && !p.IsNull)
                .OrderBy(p => p.ActorNumber)
                .Select(p => new JObject
                {
                    ["actor"] = p.ActorNumber,
                    ["name"] = p.SanitizedNickName ?? "",
                    ["local"] = p.IsLocal,
                    ["host"] = p.IsMasterClient,
                    ["user_id"] = network.GetUserID(p),
                }));
        }

        static string ModeName(NetworkSystem network)
        {
            var manager = GorillaGameManager.instance;
            if (manager != null) return manager.GameModeName() ?? "";
            // The room property is "area|queue|mode"; the manager appears a moment after joining.
            string raw = network.GameModeString ?? "";
            return raw.Substring(raw.LastIndexOf('|') + 1);
        }
    }
}
