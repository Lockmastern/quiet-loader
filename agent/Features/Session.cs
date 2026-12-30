using GorillaLocomotion;
using Newtonsoft.Json.Linq;
using QuietAgent.Modules;
using UnityEngine;

namespace QuietAgent.Features
{
    /// <summary>
    /// Counts what happened since the game started. The numbers are static, so they are still there
    /// when the menu is unloaded and loaded again.
    /// </summary>
    public sealed class Session : Feature
    {
        public override string Id => "session";
        static int tags, tagged;
        static float topSpeed;

        readonly TagWatch watch = new TagWatch();
        string room;
        bool wasTagged;

        public override void EveryFrame() => watch.EveryFrame();

        public override void EveryPhysicsStep()
        {
            var body = GTPlayer.Instance != null ? GTPlayer.Instance.playerRigidBody : null;
            if (body != null) topSpeed = Mathf.Max(topSpeed, body.linearVelocity.magnitude);
        }

        public override void Tick()
        {
            tags += watch.Look();
            var rig = GorillaTagger.Instance != null ? GorillaTagger.Instance.offlineVRRig : null;
            bool now = watch.Room != null && rig != null && rig.setMatIndex > 0;
            // If you are a tagger when you come in, nobody tagged you here.
            if (now && !wasTagged && room == watch.Room) tagged++;
            (room, wasTagged) = (watch.Room, now);
        }

        public override void Report(JObject state) => state["session"] = new JObject
        {
            ["seconds"] = Time.realtimeSinceStartup, ["tags"] = tags, ["tagged"] = tagged, ["top_speed"] = topSpeed,
        };
    }
}
