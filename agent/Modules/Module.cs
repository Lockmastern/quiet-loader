using System;
using Newtonsoft.Json.Linq;

namespace QuietAgent.Modules
{
    /// <summary>
    /// A switch, or a switch with a slider. The app lists every module in <c>Runner.Awake</c>, so a
    /// new one needs only its class and a mention there. It must affect nobody but the user.
    /// </summary>
    public abstract class Module
    {
        /// <summary>Also the name in the app's settings file. Do not change it later.</summary>
        public abstract string Id { get; }
        public abstract string Name { get; }
        public abstract string About { get; }
        public abstract string Group { get; }

        // A module with a range gets a slider.
        public virtual float Min => 0;
        public virtual float Max => 0;
        public virtual float Step => 1;
        public virtual float Default => 1;
        public virtual string Suffix => "";

        /// <summary>Null while the module is off.</summary>
        public float? Value { get; internal set; }
        public string Unavailable { get; internal set; }
        /// <summary>Shows a message in the app.</summary>
        public Action<string> Say { get; internal set; }

        /// <summary>Throws if this game version lacks something the module needs.</summary>
        public virtual void Probe() { }
        /// <summary>Runs four times a second while the module is on, and right after a change.</summary>
        public abstract void Apply(float value);
        /// <summary>Puts back everything the module changed.</summary>
        public abstract void Undo();

        public JObject Describe() => new JObject
        {
            ["id"] = Id, ["name"] = Name, ["about"] = About, ["group"] = Group,
            ["min"] = Min, ["max"] = Max, ["step"] = Step, ["default"] = Default, ["suffix"] = Suffix,
            ["value"] = Value, ["unavailable"] = Unavailable,
        };
    }
}
