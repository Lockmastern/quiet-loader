using System;
using System.Collections.Generic;
using System.Reflection;
using Newtonsoft.Json.Linq;

namespace QuietAgent.Features
{
    /// <summary>An error whose message is meant for the user.</summary>
    public sealed class UserError : Exception
    {
        public UserError(string message) : base(message) { }
    }

    /// <summary>
    /// One group of functions. <see cref="Runner"/> calls every method on the main thread and
    /// switches the feature off if one throws anything other than <see cref="UserError"/>.
    /// </summary>
    public abstract class Feature
    {
        public abstract string Id { get; }
        public string Unavailable { get; internal set; }

        /// <summary>Checks that the game members this feature needs still exist.</summary>
        public virtual void Probe() { }
        /// <summary>Returns true if the command belongs to this feature.</summary>
        public virtual bool Handle(string command, JObject args) => false;
        public virtual void EveryFrame() { }
        /// <summary>After everything else in the frame, so it can hold a value the game just set.</summary>
        public virtual void EveryLateFrame() { }
        public virtual void EveryPhysicsStep() { }
        /// <summary>Runs four times a second.</summary>
        public virtual void Tick() { }
        public virtual void Report(JObject state) { }
        /// <summary>Puts back every value the feature changed.</summary>
        public virtual void Restore() { }

        protected const BindingFlags Any =
            BindingFlags.Instance | BindingFlags.Static | BindingFlags.Public | BindingFlags.NonPublic;

        protected static FieldInfo Field(Type type, string name) =>
            type.GetField(name, Any) ?? throw new MissingFieldException(type.Name, name);

        protected static PropertyInfo Property(Type type, string name) =>
            type.GetProperty(name, Any) ?? throw new MissingMemberException(type.Name, name);

        protected static MethodInfo Method(Type type, string name, params Type[] args) =>
            type.GetMethod(name, Any, null, args, null) ?? throw new MissingMethodException(type.Name, name);

        protected static T? Optional<T>(JObject args, string name) where T : struct
        {
            var token = args[name];
            return token == null || token.Type == JTokenType.Null ? (T?)null : token.Value<T>();
        }
    }
}
