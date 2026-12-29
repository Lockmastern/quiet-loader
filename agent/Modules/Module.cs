using System;
using Newtonsoft.Json.Linq;

namespace QuietAgent.Modules
{
    /// <summary>The tab of the app that lists a module. The names are part of the protocol.</summary>
    public enum Category { General, Movement, Visual, Room, Advantage }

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

        // A module with a range gets a slider.
        public virtual float Min => 0;
        public virtual float Max => 0;
        public virtual float Step => 1;
        public virtual float Default => 1;
        public virtual string Suffix => "";

        /// <summary>These change the game for others, so they pause in normal public rooms.</summary>
        public bool Restricted => Category == Category.Movement || Category == Category.Advantage;

        /// <summary>Null while the module is off.</summary>
        public float? Value { get; internal set; }
        public bool Paused { get; internal set; }
        public string Unavailable { get; internal set; }
        /// <summary>Shows a message in the app.</summary>
        public Action<string> Say { get; internal set; }

        /// <summary>Throws if this game version lacks something the module needs.</summary>
        public virtual void Probe() { }
        /// <summary>Runs four times a second while the module is on, and right after a change.</summary>
        public virtual void Apply(float value) { }
        public virtual void EveryFrame(float value) { }
        public virtual void EveryPhysicsStep(float value) { }
        /// <summary>Puts back everything the module changed.</summary>
        public abstract void Undo();

        public JObject Describe() => new JObject
        {
            ["id"] = Id, ["name"] = Name, ["about"] = About, ["group"] = Group,
            ["category"] = Category.ToString().ToLowerInvariant(),
            ["min"] = Min, ["max"] = Max, ["step"] = Step, ["default"] = Default, ["suffix"] = Suffix,
            ["value"] = Value, ["paused"] = Paused && Value.HasValue, ["unavailable"] = Unavailable,
        };
    }
}
