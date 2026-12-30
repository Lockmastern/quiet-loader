using System;
using System.Linq;
using System.Reflection;
using Newtonsoft.Json;
using Newtonsoft.Json.Linq;
using QuietAgent.Features;
using QuietAgent.Modules;
using UnityEngine;

namespace QuietAgent
{
    /// <summary>Runs on the main thread: takes commands, drives features and reports state.</summary>
    public sealed class Runner : MonoBehaviour
    {
        const int Protocol = 1; // keep in step with crates/protocol

        Feature[] features;
        Menu menu;
        Pipes pipes;
        int greeted;
        float nextTick;
        bool stopping;

        void Awake()
        {
            var visuals = new Visuals();
            var comfort = new Comfort();
            var modules = new ModuleHost(Log,
                new SpeedBoost(), new SpeedLimit(), new PullMod(), new Gravity(), new SlowFall(), new Bounce(),
                new Fly(), new FlyThroughWalls(), new Swim(),
                new WebSwing(), new Glide(), new AirControl(), new AirBrake(),
                new Jetpack(), new Dash(), new Grapple(), new Checkpoint(), new Rewind(),
                new Platforms(), new WallWalk(), new Race(), new SurfaceGrip(), new LongArms(), new NoTagFreeze(),
                new NoFog(), new NoParticles(), new BlackAndWhite(), new ColorFilter(),
                new Esp(), new EspDistance(), new Tracers(), new PlayerTrails(), new Radar(), new EspColors(),
                new NameTags(), new NameDetails(), new HideCosmetics(),
                new Crosshair(), new Readout(), new HandTrails(), new LandingMarker(), new SpeedLines(),
                new TagReach(), new ShowTagReach(), new ReachLight(), new TagCounter(), new TagGun(),
                new TaggerAlarm(), new TaggerArrows(), new NearestLine(), new PlayersLeft(), new SurvivalTimer(),
                new EscapeArrow(), new TaggerDistance(),
                new BackgroundSaver(visuals), new GameVolume(), new BackgroundMute(),
                new Vibration(), new MusicVolume(), new BreakReminder(), new LagWarning(), new BatteryWarning(), new Coordinates(),
                new MuteEveryone(comfort), new JoinNotices(), new TagNotices(), new HostNotices(),
                new VoiceLimiter(comfort), new NearbyVoices(comfort), new FocusVoice(comfort), new WhoTalks(), new HandTaps(),
                new Punch(), new RocketJump(), new GhostMonke(), new Dance(), new ColorCycle(), new AirDrawing());
            void SendNow(JObject message) { if (pipes.Connected) Send(message); }
            menu = new Menu(SendNow);
            features = new Feature[]
                { new Dashboard(), new Session(), visuals, new Sky(), new Room(), comfort, new Voices(SendNow), new Reporting(), new Master(), new Checker(SendNow), new Friends(), new Computer(), new Keybinds(SendNow), modules, new Notifications(), menu };
            foreach (var feature in features) Guard(feature, feature.Probe);
            pipes = new Pipes();
        }

        void Update()
        {
            if (stopping) return;
            if (!pipes.Connected && greeted != 0) menu.Disconnected();
            if (pipes.Connected && greeted != pipes.Session)
            {
                greeted = pipes.Session;
                Hello();
            }
            while (!stopping && pipes.TryReceive(out var line)) Receive(line);
            if (stopping) return;
            foreach (var feature in features) Guard(feature, feature.EveryFrame);

            if (Time.unscaledTime < nextTick) return;
            nextTick = Time.unscaledTime + 0.25f;
            foreach (var feature in features) Guard(feature, feature.Tick);
            if (!pipes.Connected) return;
            var state = new JObject { ["type"] = "state" };
            // In order: Dashboard lists the players, later features add to each entry.
            foreach (var feature in features) Guard(feature, () => feature.Report(state));
            state["features"] = new JArray(features.Select(f => new JObject
            {
                ["id"] = f.Id, ["available"] = f.Unavailable == null, ["reason"] = f.Unavailable,
            }));
            Send(state);
        }

        void LateUpdate()
        {
            if (stopping) return;
            foreach (var feature in features) Guard(feature, feature.EveryLateFrame);
        }

        void FixedUpdate()
        {
            if (stopping) return;
            foreach (var feature in features) Guard(feature, feature.EveryPhysicsStep);
        }

        void Hello()
        {
            Send(new JObject
            {
                ["type"] = "hello",
                ["protocol"] = Protocol,
                ["agent_version"] = Assembly.GetExecutingAssembly().GetName().Version.ToString(3),
                ["game_version"] = Application.version,
                ["unity_version"] = Application.unityVersion,
            });
        }

        void Receive(string line)
        {
            ulong id = 0;
            string error = null;
            try
            {
                var message = JObject.Parse(line);
                id = (ulong)message["id"];
                string command = (string)message["cmd"];
                if (command == "unload") { Stop(id); return; }
                error = Dispatch(command, message);
            }
            catch (Exception e) { error = "Bad command: " + e.Message; }
            Result(id, error);
        }

        string Dispatch(string command, JObject message)
        {
            foreach (var feature in features)
            {
                bool handled = false;
                try { handled = feature.Handle(command, message); }
                catch (UserError e) { return e.Message; }
                catch (Exception e)
                {
                    if (feature.Unavailable == null) Disable(feature, e);
                    return feature.Unavailable;
                }
                if (handled) return feature.Unavailable;
            }
            return "Unknown command: " + command;
        }

        void Guard(Feature feature, Action action)
        {
            if (feature.Unavailable != null) return;
            try { action(); }
            catch (Exception e) { Disable(feature, e); }
        }

        void Disable(Feature feature, Exception e)
        {
            e = (e as TargetInvocationException)?.InnerException ?? e;
            feature.Unavailable = $"{e.GetType().Name}: {e.Message}";
            try { feature.Restore(); } catch { /* already reporting the first error */ }
            Log("error", $"{feature.Id} switched off. {e}");
        }

        void Stop(ulong id)
        {
            stopping = true;
            foreach (var feature in features)
            {
                try { feature.Restore(); }
                catch (Exception e) { Log("error", $"{feature.Id} could not be restored: {e.Message}"); }
            }
            Result(id, null);
            Send(new JObject { ["type"] = "bye" });
            Destroy(gameObject);
        }

        void OnDestroy()
        {
            pipes?.Stop();
            Loader.MarkStopped();
        }

        void Result(ulong id, string error) => Send(new JObject
        {
            ["type"] = "result", ["id"] = id, ["ok"] = error == null, ["message"] = error,
        });

        void Log(string level, string text) =>
            Send(new JObject { ["type"] = "log", ["level"] = level, ["message"] = text });

        void Send(JObject message) => pipes?.Send(message.ToString(Formatting.None));
    }
}
