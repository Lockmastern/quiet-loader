using GorillaLocomotion;
using UnityEngine;

namespace QuietAgent.Modules
{
    public abstract class AdvantageModule : Module
    {
        public override Category Category => Category.Advantage;
    }

    public sealed class PlayerBoxes : AdvantageModule
    {
        public override string Id => "player_boxes";
        public override string Name => "Boxes around players";
        public override string About => "Seen through walls. Orange is tagged, green is not";
        public override string Group => "Seeing players";
        readonly Draw.Lines lines = new Draw.Lines();

        public override void EveryFrame(float value)
        {
            lines.Begin();
            var camera = Camera.main;
            if (camera != null)
                foreach (var rig in Draw.OtherPlayers()) Box(lines, camera.transform, rig);
            lines.End();
        }

        internal static void Box(Draw.Lines lines, Transform camera, VRRig rig)
        {
            float size = rig.scaleFactor;
            var middle = rig.transform.position;
            var right = Vector3.Cross(Vector3.up, camera.position - middle).normalized * 0.35f * size;
            var up = Vector3.up * 0.5f * size;
            float width = 0.004f * Mathf.Max(1, Vector3.Distance(camera.position, middle));
            lines.Add(rig.setMatIndex > 0 ? Draw.Tagged : Draw.Untagged, width, true,
                middle - right - up, middle - right + up, middle + right + up, middle + right - up);
        }

        public override void Undo() => lines.Clear();
    }

    public sealed class Tracers : AdvantageModule
    {
        public override string Id => "tracers";
        public override string Name => "Lines to players";
        public override string About => "From your right hand to everyone, through walls";
        public override string Group => "Seeing players";
        readonly Draw.Lines lines = new Draw.Lines();

        public override void EveryFrame(float value)
        {
            lines.Begin();
            var player = GTPlayer.Instance;
            if (player != null)
                foreach (var rig in Draw.OtherPlayers())
                    lines.Add(rig.setMatIndex > 0 ? Draw.Tagged : Draw.Untagged, 0.01f, false,
                        player.RightHand.controllerTransform.position, rig.transform.position);
            lines.End();
        }

        public override void Undo() => lines.Clear();
    }

    public sealed class NoTagFreeze : AdvantageModule
    {
        public override string Id => "no_tag_freeze";
        public override string Name => "No tag freeze";
        public override string About => "Keep moving right after you get tagged";
        public override string Group => "Tagging";

        public override void EveryFrame(float value)
        {
            var (tagger, player) = (GorillaTagger.Instance, GTPlayer.Instance);
            if (tagger == null || player == null) return;
            // The game also stops movement for other reasons, which stay in force.
            if (tagger.currentStatus == GorillaTagger.StatusEffect.Frozen) player.disableMovement = false;
        }

        public override void Undo() { }
    }
}
