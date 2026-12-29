using System;
using Newtonsoft.Json.Linq;

namespace QuietAgent.Modules
{
    /// <summary>The tab of the app that lists a module. The names are part of the protocol.</summary>
    public enum Category { General, Movement, Visual, Room, Advantage, Stealth, Misc, Fun }

    /// <summary>
    /// A switch, or a switch with a slider. The app lists every module in <c>Runner.Awake</c>, so a
    /// new one needs only its class and a mention there.
    /// </summary>
    public abstract class Module
    {
        /// <summary>Also the name in the app's settings file. Do not change it later.</summary>
        public abstract string Id { get; }
        public abstract string Name { get; }
        public abstract string About { get; }
        public abstract Category Category { get; }
        /// <summary>The heading above the module. Modules with the same one stand together.</summary>
        public abstract string Group { get; }

        /// <summary>Gives the module a list to pick from. Its value is then the place in this list.</summary>
        public virtual string[] Choices => Array.Empty<string>();

        // A module with a range gets a slider.
        public virtual float Min => 0;
        public virtual float Max => Math.Max(0, Choices.Length - 1);
        public virtual float Step => 1;
        public virtual float Default => Choices.Length > 0 ? 0 : 1;
        public virtual string Suffix => "";

        /// <summary>These change the game for others, so they pause in normal public rooms.</summary>
        public virtual bool Restricted => Category == Category.Movement || Category == Category.Advantage;

        /// <summary>Null while the module is off.</summary>
        public float? Value { get; internal set; }
        public bool Paused { get; internal set; }
        public string Unavailable { get; internal set; }
        /// <summary>Modules that this one takes a button from.</summary>
        public virtual string[] Replaces => Array.Empty<string>();

        internal Action<string, string> Tell { get; set; }
        /// <summary>Shows a message in the app and in the game.</summary>
        protected void Say(string text) => Tell("notice", text);
        protected void Warn(string text) => Tell("warning", text);
        /// <summary>For the app only, because the module shows it in the game itself.</summary>
        protected void SayOutside(string text) => Tell("outside", text);

        /// <summary>Throws if this game version lacks something the module needs.</summary>
        public virtual void Probe() { }
        /// <summary>Runs four times a second while the module is on, and right after a change.</summary>
        public virtual void Apply(float value) { }
        public virtual void EveryFrame(float value) { }
        /// <summary>After the game's own update, so it can hold a value the game just set this frame.</summary>
        public virtual void EveryLateFrame(float value) { }
        public virtual void EveryPhysicsStep(float value) { }
        /// <summary>Puts back everything the module changed.</summary>
        public abstract void Undo();

        public JObject Describe() => new JObject
        {
            ["id"] = Id, ["name"] = Name, ["about"] = About, ["group"] = Group,
            ["category"] = Category.ToString().ToLowerInvariant(),
            ["min"] = Min, ["max"] = Max, ["step"] = Step, ["default"] = Default, ["suffix"] = Suffix,
            ["choices"] = new JArray(Choices), ["restricted"] = Restricted,
            ["value"] = Value, ["paused"] = Paused && Value.HasValue, ["unavailable"] = Unavailable,
        };
    }
}
