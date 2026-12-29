using QuietAgent.Features;

namespace QuietAgent.Modules
{
    public sealed class BackgroundSaver : Module
    {
        readonly Visuals visuals;
        public BackgroundSaver(Visuals visuals) => this.visuals = visuals;

        public override string Id => "background_saver";
        public override string Name => "Save power in the background";
        public override string About => "30 FPS while another window is in front. Not in VR";
        public override Category Category => Category.General;
        public override string Group => "Performance";

        // Visuals owns the frame rate, so the two cannot overwrite each other.
        public override void Apply(float value) => visuals.SetSaver(true);
        public override void Undo() => visuals.SetSaver(false);
    }
}
