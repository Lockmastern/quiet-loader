using System.Collections.Generic;
using System.Linq;
using GorillaLocomotion;
using GorillaNetworking;
using Photon.Pun;
using UnityEngine;

namespace QuietAgent.Modules
{
    /// <summary>
    /// Moves the arms of your gorilla. The game poses it in VRRig.PostTick and sends the places of the
    /// hands to others, so this does that step itself and then moves the hands. Your real hands, which
    /// push and climb, stay where they are.
    /// </summary>
    public sealed class Dance : FunModule
    {
        public override string Id => "dance";
        public override string Name => "Dance";
        public override string About => "Your gorilla dances while you move as usual. Others see its arms and turns too";
        public override string Group => "Showing off";
        public override string[] Choices => new[] { "Griddy", "Wave", "T-pose", "Spin" };

        public static bool On { get; private set; }
        VRRig rig;
        GorillaIK ik;

        public override void Probe() => GhostMonke.Find();

        public override void EveryLateFrame(float value)
        {
            var current = GorillaTagger.Instance != null ? GorillaTagger.Instance.offlineVRRig : null;
            if (current == null) { rig = null; return; }
            if (rig != current)
            {
                (rig, ik) = (current, current.GetComponent<GorillaIK>());
                On = true;
                GhostMonke.Pose(rig, false);
            }
            // Ghost monke wants it to stay in place, but it may dance there.
            if (!GhostMonke.On) rig.PostTick();

            float time = Time.time, beat = Mathf.Sin(time * 9);
            if ((int)value == 3 && !GhostMonke.On) rig.transform.rotation *= Quaternion.Euler(0, time * 360 % 360, 0);
            switch ((int)value)
            {
                case 0:
                    Hand(false, new Vector3(-0.1f, -0.45f + 0.15f * beat, 0.45f + 0.35f * beat));
                    Hand(true, new Vector3(0.1f, -0.45f - 0.15f * beat, 0.45f - 0.35f * beat));
                    break;
                case 1:
                    Hand(true, new Vector3(0.35f + 0.25f * beat, 0.8f, 0.1f));
                    break;
                default:
                    Hand(false, Vector3.left * 0.98f);
                    Hand(true, Vector3.right * 0.98f);
                    break;
            }
        }

        /// <summary>
        /// Puts a hand somewhere around its shoulder, in arm lengths and in the directions of the body.
        /// </summary>
        void Hand(bool right, Vector3 place)
        {
            if (ik == null) return;
            var (shoulder, elbow, hand) = right ? (ik.rightUpperArm, ik.rightLowerArm, ik.rightHand) : (ik.leftUpperArm, ik.leftLowerArm, ik.leftHand);
            float arm = Vector3.Distance(shoulder.position, elbow.position) + Vector3.Distance(elbow.position, hand.position);
            var way = rig.transform.rotation * place;
            (right ? rig.rightHand : rig.leftHand).rigTarget.position = shoulder.position + way * arm;
        }

        public override void Undo()
        {
            On = false;
            if (rig != null && !GhostMonke.On) GhostMonke.Pose(rig, true);
            rig = null;
        }
    }

    /// <summary>
    /// Fades your gorilla through the user's colors. Others accept a new color only while you are near
    /// the computer or a wardrobe, so it is sent only there, and seldom. The saved color stays as it is.
    /// </summary>
    public sealed class ColorCycle : FunModule
    {
        const float Smooth = 0.1f, SendEvery = 2;

        public override string Id => "color_cycle";
        public override string Name => "Color cycle";
        public override string About => "Fades through the colors you pick on the Visual tab. Others see it only near the computer or a wardrobe";
        public override string Group => "Showing off";
        public override float Min => 2;
        public override float Max => 30;
        public override float Default => 5;
        public override string Suffix => " s";

        /// <summary>Set by the app.</summary>
        public static Color[] Colors { get; set; } = { Color.red, Color.green, Color.blue };
        public static bool On { get; private set; }
        /// <summary>The user's own, as the game saved it.</summary>
        public static Color Own => new Color(PlayerPrefs.GetFloat("redValue", 0), PlayerPrefs.GetFloat("greenValue", 0), PlayerPrefs.GetFloat("blueValue", 0));

        float nextShow, nextSend, place;

        public override void EveryFrame(float value)
        {
            place += Time.deltaTime / value;
            if (Time.time < nextShow || Colors.Length == 0) return;
            nextShow = Time.time + Smooth;
            var tagger = GorillaTagger.Instance;
            if (tagger == null || tagger.offlineVRRig == null) return;
            On = true;
            place %= Colors.Length;
            int i = (int)place % Colors.Length;
            Put(tagger, Color.Lerp(Colors[i], Colors[(i + 1) % Colors.Length], place - i));
        }

        void Put(GorillaTagger tagger, Color color)
        {
            tagger.UpdateColor(color.r, color.g, color.b);
            if (Time.time < nextSend || !Accepted()) return;
            nextSend = Time.time + SendEvery;
            if (tagger.myVRRig != null) tagger.myVRRig.SendRPC("RPC_InitializeNoobMaterial", RpcTarget.Others, color.r, color.g, color.b);
        }

        /// <summary>The same places the others' games look at.</summary>
        static bool Accepted()
        {
            var network = NetworkSystem.Instance;
            if (network == null || !network.InRoom || network.LocalPlayer == null) return false;
            var computer = GorillaComputer.instance;
            return computer != null && computer.friendJoinCollider != null
                    && computer.friendJoinCollider.playerIDsCurrentlyTouching.Contains(network.LocalPlayer.UserId)
                || CosmeticWardrobeProximityDetector.IsUserNearWardrobe(network.LocalPlayer.ActorNumber);
        }

        public override void Undo()
        {
            if (On && GorillaTagger.Instance != null && GorillaTagger.Instance.offlineVRRig != null) Put(GorillaTagger.Instance, Own);
            On = false;
            place = nextShow = 0;
        }
    }

    /// <summary>Lines in the air that only the user sees. They are gone when it is switched off.</summary>
    public sealed class AirDrawing : FunModule
    {
        const int MostLines = 200, MostPoints = 500;

        public override string Id => "air_drawing";
        public override string Name => "Air drawing";
        public override string About => $"{(Controls.VR ? "From your right finger" : "In front of you")}, in your color. Only you see it. "
            + $"{Controls.How("Hold", Button.Draw)}. Undo: {Controls.Name(Button.DrawUndo)}. Clear: {Controls.Name(Button.DrawClear)}";
        public override string Group => "Air drawing";
        public override float Min => 5;
        public override float Max => 60;
        public override float Step => 5;
        public override float Default => 20;
        public override string Suffix => " mm";

        readonly List<LineRenderer> lines = new List<LineRenderer>();
        Material material;
        LineRenderer line;
        Vector3 last;
        bool undoDown;

        public override void EveryFrame(float value)
        {
            var player = GTPlayer.Instance;
            if (player == null) return;
            bool undo = Controls.Held(Button.DrawUndo);
            if (undo && !undoDown) Remove(lines.Count - 1);
            undoDown = undo;
            if (Controls.Held(Button.DrawClear)) while (lines.Count > 0) Remove(0);

            if (!Controls.Held(Button.Draw)) { line = null; return; }
            var at = Tip(player);
            if (line == null) Begin(at, value, player.scale);
            else if (Vector3.Distance(at, last) > 0.01f * player.scale)
            {
                Add(at);
                // A new one goes on where this one ends.
                if (line.positionCount >= MostPoints) Begin(at, value, player.scale);
            }
        }

        static Vector3 Tip(GTPlayer player)
        {
            if (Controls.VR)
            {
                var aim = Finger.Aim(player);
                return aim.origin + aim.direction * Finger.Length * player.scale;
            }
            // Without controllers the hand does not move, so you draw with the view.
            var head = player.headCollider.transform;
            return head.position + head.forward * player.scale;
        }

        void Begin(Vector3 at, float value, float scale)
        {
            if (material == null) material = Draw.Material(Color.white);
            if (lines.Count == MostLines) Remove(0);
            var host = new GameObject("QuietDrawing");
            Object.DontDestroyOnLoad(host);
            line = host.AddComponent<LineRenderer>();
            line.sharedMaterial = material;
            line.startWidth = line.endWidth = value / 1000 * scale;
            line.numCapVertices = line.numCornerVertices = 4;
            var color = GorillaTagger.Instance != null ? GorillaTagger.Instance.offlineVRRig.playerColor : Color.white;
            line.startColor = line.endColor = new Color(color.r, color.g, color.b, 1);
            line.positionCount = 0;
            lines.Add(line);
            // Two points, so a tap makes a dot.
            Add(at);
            Add(at + Vector3.up * 0.001f);
        }

        void Add(Vector3 at)
        {
            line.positionCount++;
            line.SetPosition(line.positionCount - 1, last = at);
        }

        void Remove(int i)
        {
            if (i < 0) return;
            if (lines[i] == line) line = null;
            if (lines[i] != null) Object.Destroy(lines[i].gameObject);
            lines.RemoveAt(i);
        }

        public override void Undo()
        {
            while (lines.Count > 0) Remove(0);
            if (material != null) Object.Destroy(material);
            material = null;
            undoDown = false;
        }
    }
}
