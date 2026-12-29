namespace QuietAgent.Modules
{
    public sealed class Vibration : Module
    {
        public override string Id => "vibration";
        public override string Name => "Controller vibration";
        public override string About => "Strength when you touch things, tag or get tagged";
        public override Category Category => Category.General;
        public override string Group => "Hands";
        public override float Max => 100;
        public override float Step => 5;
        public override float Default => 50;
        public override string Suffix => "%";

        GorillaTagger tagger;
        float tap, tag, tagged;

        public override void Apply(float value)
        {
            var current = GorillaTagger.Instance;
            if (current == null) return;
            if (tagger != current)
            {
                tagger = current;
                (tap, tag, tagged) = (current.tapHapticStrength, current.tagHapticStrength, current.taggedHapticStrength);
            }
            Set(value / 100);
        }

        void Set(float part)
        {
            tagger.tapHapticStrength = tap * part;
            tagger.tagHapticStrength = tag * part;
            tagger.taggedHapticStrength = tagged * part;
        }

        public override void Undo()
        {
            if (tagger != null) Set(1);
            tagger = null;
        }
    }
}
