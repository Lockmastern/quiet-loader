using System.Collections.Generic;
using System.Linq;
using GorillaLocomotion;
using UnityEngine;

namespace QuietAgent.Modules
{
    /// <summary>
    /// Times you from one spot to another. The best run comes along as a ghost. Each course keeps its
    /// own best until the game closes, so every map can have one or more.
    /// </summary>
    public sealed class Race : MovementModule
    {
        const float Near = 1.5f, Interval = 0.05f, Longest = 600;
        const int MostCourses = 20;

        public override string Id => "race";
        public override string Name => "Race timer";
        public override string About =>
            $"Stand where you want them. Start: {Controls.Name(Button.RaceStart)}. Finish: {Controls.Name(Button.RaceFinish)}. Your best run comes along as a ghost";
        public override string Group => "Race";
        /// <summary>It only watches you.</summary>
        public override bool Restricted => false;

        struct Moment { public Vector3 Head, Left, Right; }

        sealed class Course
        {
            public Vector3 Start;
            public Vector3? Finish;
            public List<Moment> Best;
            public float Time;
        }

        static readonly List<Course> courses = new List<Course>();
        static readonly Color Green = new Color(0.3f, 1, 0.4f, 0.9f), Red = new Color(1, 0.35f, 0.3f, 0.9f), Pale = new Color(0.6f, 0.85f, 1, 0.35f);
        readonly Draw.Lines rings = new Draw.Lines();
        readonly Draw.Shapes ghost = new Draw.Shapes(PrimitiveType.Sphere);
        readonly List<Moment> run = new List<Moment>();
        Course course;
        float? began;
        bool ready, startDown, finishDown;

        public override void EveryFrame(float value)
        {
            var player = GTPlayer.Instance;
            if (player == null) return;
            var at = player.bodyCollider.transform.position;
            Buttons(at);
            Follow(player, at);
            Show(player, at);
        }

        void Buttons(Vector3 at)
        {
            bool start = Controls.Held(Button.RaceStart), finish = Controls.Held(Button.RaceFinish);
            if (start && !startDown)
            {
                courses.RemoveAll(c => Vector3.Distance(c.Start, at) < Near * 2);
                if (courses.Count == MostCourses) courses.RemoveAt(0);
                courses.Add(course = new Course { Start = at });
                (began, ready) = (null, false);
                Hud.Message("race", "Start is here. Now go to the finish", 4);
            }
            if (finish && !finishDown)
            {
                if (course == null) Hud.Message("race", "Set the start first", 3);
                else
                {
                    // Rings that overlap could not tell a start from a finish. One ring makes a lap.
                    bool lap = Vector3.Distance(at, course.Start) < Near * 2;
                    (course.Finish, course.Best) = (lap ? course.Start : at, null);
                    (began, ready) = (null, false);
                    Hud.Message("race", lap ? "A lap: the finish is the start" : "Finish is here. Go back to the start", 4);
                }
            }
            (startDown, finishDown) = (start, finish);
        }

        void Follow(GTPlayer player, Vector3 at)
        {
            if (began is float since)
            {
                float time = Time.time - since;
                while (run.Count <= time / Interval)
                    run.Add(new Moment
                    {
                        Head = player.headCollider.transform.position,
                        Left = player.LeftHand.controllerTransform.position,
                        Right = player.RightHand.controllerTransform.position,
                    });
                if (Vector3.Distance(at, course.Finish.Value) < Near) { Done(time); return; }
                if (time > Longest) { began = null; return; }
            }
            // Back at a start, also in the middle of a run.
            var here = courses.LastOrDefault(c => c.Finish.HasValue && Vector3.Distance(c.Start, at) < Near);
            if (here != null) { course = here; ready = true; began = null; return; }
            if (!ready) return;
            ready = false;
            began = Time.time;
            run.Clear();
        }

        void Done(float time)
        {
            began = null;
            bool first = course.Best == null, best = first || time < course.Time;
            string text = Text(time);
            if (!first) text += best ? $", {Text(course.Time - time)} faster" : $", {Text(time - course.Time)} behind your best";
            else text += ", the first run";
            Hud.Message("race", text, 6);
            SayOutside("Race: " + text);
            if (best) (course.Best, course.Time) = (new List<Moment>(run), time);
        }

        void Show(GTPlayer player, Vector3 at)
        {
            rings.Begin();
            if (course != null)
            {
                Ring(course.Start, Green, player.scale);
                if (course.Finish.HasValue && course.Finish != course.Start) Ring(course.Finish.Value, Red, player.scale);
            }
            rings.End();

            string best = course?.Best == null ? "" : $"  best {Text(course.Time)}";
            string line = course == null ? "Race: no start yet" : course.Finish == null ? "Race: no finish yet"
                : began is float since ? $"Race: {Text(Time.time - since)}{best}" : ready ? $"Race: ready{best}" : $"Race: go to the green ring{best}";
            Hud.Line("race", line);

            ghost.Begin();
            if (course?.Best != null && (began.HasValue || ready))
            {
                float place = (began.HasValue ? Time.time - began.Value : 0) / Interval;
                int i = Mathf.Min((int)place, course.Best.Count - 1), next = Mathf.Min(i + 1, course.Best.Count - 1);
                var (a, b) = (course.Best[i], course.Best[next]);
                float share = Mathf.Clamp01(place - i);
                var head = Vector3.Lerp(a.Head, b.Head, share);
                // Around your own eyes it would only be fog.
                if (Vector3.Distance(head, player.headCollider.transform.position) > 0.7f * player.scale)
                {
                    float size = player.scale;
                    ghost.Add(Pale, head, Quaternion.identity, Vector3.one * 0.3f * size);
                    ghost.Add(Pale, head + Vector3.down * 0.4f * size, Quaternion.identity, new Vector3(0.38f, 0.6f, 0.32f) * size);
                    ghost.Add(Pale, Vector3.Lerp(a.Left, b.Left, share), Quaternion.identity, Vector3.one * 0.13f * size);
                    ghost.Add(Pale, Vector3.Lerp(a.Right, b.Right, share), Quaternion.identity, Vector3.one * 0.13f * size);
                }
            }
            ghost.End();
        }

        void Ring(Vector3 center, Color color, float scale) => rings.Add(color, 0.04f * scale, true,
            Enumerable.Range(0, 32).Select(i => center + Quaternion.Euler(0, i * 360f / 32, 0) * Vector3.forward * Near).ToArray());

        static string Text(float seconds)
        {
            int hundredths = Mathf.RoundToInt(seconds * 100);
            return $"{hundredths / 6000}:{hundredths / 100 % 60:00}.{hundredths % 100:00}";
        }

        public override void Undo()
        {
            (began, ready, startDown, finishDown) = (null, false, false, false);
            run.Clear();
            rings.Clear();
            ghost.Clear();
            Hud.Line("race", null);
            Hud.EndMessage("race");
        }
    }
}
