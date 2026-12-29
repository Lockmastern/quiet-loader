using System;
using System.IO.MemoryMappedFiles;
using System.Linq;
using GorillaLocomotion;
using Newtonsoft.Json.Linq;
using QuietAgent.Modules;
using UnityEngine;
using UnityEngine.InputSystem;
using UnityEngine.Rendering;
using Object = UnityEngine.Object;

namespace QuietAgent.Features
{
    /// <summary>
    /// The app's own window on a panel in the game. The app draws the picture and handles the
    /// clicks. This shows it and reports where the user points.
    /// </summary>
    public sealed class Menu : Feature
    {
        // The size of a picture without the keyboard, in pixels. Keep in step with lite/panel.rs.
        const int Width = 1140, Height = 810, MostHeight = 1008, Header = 16;
        const float PanelWidth = 0.62f, Reach = 4;
        const float PointInterval = 1f / 60;

        readonly Action<JObject> send;
        readonly byte[] pixels = new byte[Width * MostHeight * 4];
        bool enabled, open, wasPressed;
        GameObject panel;
        Transform pointer;
        Texture2D texture;
        Material picture, mark;
        Color accent = new Color(0f, 0f, 0.5f);
        Vector3 place, size;
        float near = 1, bigger = 1;
        readonly Draw.Lines ray = new Draw.Lines(4001);
        MemoryMappedFile file;
        MemoryMappedViewAccessor view;
        uint shown;
        int visible = Height;
        float nextPoint, scrolled;
        string lastPoint;

        public Menu(Action<JObject> send) => this.send = send;

        public override string Id => "menu";

        // Always part of the game, because its own flat menus need it.
        static Shader Flat() => Shader.Find("UI/Default") ?? throw new MissingReferenceException("UI/Default");
        public override void Probe() => Flat();

        public override bool Handle(string command, JObject args)
        {
            switch (command)
            {
                case "set_menu":
                    enabled = (bool)args["enabled"];
                    Controls.StickScrolls = (bool)args["stick"];
                    Controls.DeadZone = Mathf.Clamp((float)args["dead_zone"], 0.05f, 0.95f);
                    bigger = Mathf.Clamp((float)args["size"], 0.5f, 1.5f);
                    var rgb = args["accent"].ToObject<int[]>();
                    accent = new Color32((byte)rgb[0], (byte)rgb[1], (byte)rgb[2], 255);
                    if (mark != null) mark.color = accent;
                    if (!enabled) Close();
                    return true;
                case "close_menu":
                    Close();
                    return true;
                case "menu_picture":
                    if (open) Connect((string)args["name"]);
                    return true;
                default: return false;
            }
        }

        /// <summary>The app is gone, so nothing draws the picture any more.</summary>
        public void Disconnected()
        {
            enabled = false;
            Close();
        }

        void Connect(string name)
        {
            Release();
            file = MemoryMappedFile.OpenExisting(name, MemoryMappedFileRights.Read);
            view = file.CreateViewAccessor(0, Header + 2L * Width * MostHeight * 4, MemoryMappedFileAccess.Read);
            shown = 0;
        }

        void Release()
        {
            view?.Dispose();
            file?.Dispose();
            view = null;
            file = null;
        }

        public override void EveryFrame()
        {
            bool pressed = enabled && Controls.MenuButton;
            if (pressed && !wasPressed)
            {
                if (open) { Close(); send(new JObject { ["type"] = "menu", ["open"] = false }); }
                else { open = Controls.MenuOpen = true; Controls.StartScrolling(); send(new JObject { ["type"] = "menu", ["open"] = true }); }
            }
            wasPressed = pressed;
            if (!open || view == null) return;
            ReadPicture();
            // The first picture is ready.
            if (shown != 0 && panel == null) Build();
            if (panel != null) { Fit(); Point(); }
        }

        void ReadPicture()
        {
            uint number = view.ReadUInt32(0);
            if (number == shown || number == 0) return;
            int height = view.ReadInt32(8 + (int)(number % 2) * 4);
            if (view.ReadInt32(4) != Width || height < Height || height > MostHeight)
                throw new UserError("The menu's picture has an unexpected size");
            int size = Width * height * 4;
            view.ReadArray(Header + number % 2 * (long)Width * MostHeight * 4, pixels, 0, size);
            // Overtaken while copying. The next frame gets the newer one.
            if (view.ReadUInt32(0) != number) return;
            if (texture == null)
                texture = new Texture2D(Width, MostHeight, TextureFormat.BGRA32, true)
                    { filterMode = FilterMode.Trilinear, anisoLevel = 4, wrapMode = TextureWrapMode.Clamp };
            texture.SetPixelData(pixels, 0);
            texture.Apply(true);
            shown = number;
            if (height != visible) { visible = height; if (panel != null) Shape(); }
        }

        void Build()
        {
            var camera = Draw.View();
            var player = GTPlayer.Instance;
            if (camera == null || player == null) return;
            panel = new GameObject("QuietMenu", typeof(MeshFilter), typeof(MeshRenderer));
            var ahead = Vector3.ProjectOnPlane(camera.transform.forward, Vector3.up).normalized;
            if (ahead == Vector3.zero) ahead = camera.transform.up;
            float scale = player.scale;
            panel.transform.SetParent(player.turnParent.transform, false);
            panel.transform.rotation = Quaternion.LookRotation(ahead);
            panel.transform.position = camera.transform.position + (ahead * 0.62f + Vector3.up * 0.2f) * scale;
            // Whatever the parent's scale is, the panel has the size of the player.
            float parent = panel.transform.parent.lossyScale.x;
            panel.transform.localScale = Vector3.one * (scale / (parent == 0 ? 1 : parent));
            picture = new Material(Flat()) { mainTexture = texture, renderQueue = 4000 };
            // Hands and bodies in front of it cover it. Fit() keeps it out of the walls.
            picture.SetInt("unity_GUIZTestMode", (int)CompareFunction.LessEqual);
            var renderer = panel.GetComponent<MeshRenderer>();
            renderer.sharedMaterial = picture;
            renderer.shadowCastingMode = ShadowCastingMode.Off;
            Shape();
            (place, size, near) = (panel.transform.localPosition, panel.transform.localScale, 1);

            var dot = new GameObject("QuietMenuPointer", typeof(MeshFilter), typeof(MeshRenderer));
            dot.transform.SetParent(panel.transform, false);
            dot.GetComponent<MeshFilter>().mesh = Quad(-0.5f, -0.5f, 0.5f, 0.5f, 0, 1);
            mark = new Material(Flat()) { mainTexture = Draw.Disc(), color = accent, renderQueue = 4002 };
            mark.SetInt("unity_GUIZTestMode", (int)CompareFunction.LessEqual);
            dot.GetComponent<MeshRenderer>().sharedMaterial = mark;
            dot.transform.localScale = Vector3.one * 0.011f;
            pointer = dot.transform;
        }

        /// <summary>
        /// A wall between the eyes and the menu would hide it. The menu then comes closer and gets
        /// smaller by the same amount, so it looks the same.
        /// </summary>
        void Fit()
        {
            var (camera, player) = (Draw.View(), GTPlayer.Instance);
            if (camera == null || player == null) return;
            var eye = camera.transform.position;
            var parent = panel.transform.parent;
            var middle = parent.TransformPoint(place);
            float height = PanelWidth * visible / Width, scale = parent.lossyScale.x * size.x * bigger, free = 1;
            for (int x = -1; x <= 1; x++)
                for (int y = 0; y <= 2; y++)
                {
                    var way = middle + panel.transform.rotation * new Vector3(x * PanelWidth / 2, -y * height / 2, 0) * scale - eye;
                    if (Physics.Raycast(eye, way, out var hit, way.magnitude * 1.05f, player.locomotionEnabledLayers, QueryTriggerInteraction.Ignore))
                        free = Mathf.Min(free, hit.distance / way.magnitude * 0.92f);
                }
            free = Mathf.Max(free, 0.25f);
            // In at once, back out slowly.
            near = free < near ? free : Mathf.MoveTowards(near, free, Time.unscaledDeltaTime);
            panel.transform.position = eye + (middle - eye) * near;
            panel.transform.localScale = size * (near * bigger);
        }

        /// <summary>The top left corner stays put while the keyboard comes and goes.</summary>
        void Shape()
        {
            float height = PanelWidth * visible / Width;
            panel.GetComponent<MeshFilter>().mesh =
                Quad(-PanelWidth / 2, -height, PanelWidth / 2, 0, (float)visible / MostHeight, 0);
        }

        /// <summary>The pictures come with the top row first, so the texture stands on its head.</summary>
        static Mesh Quad(float left, float bottom, float right, float top, float vBottom, float vTop)
        {
            var mesh = new Mesh
            {
                vertices = new[] { new Vector3(left, bottom), new Vector3(left, top), new Vector3(right, top), new Vector3(right, bottom) },
                uv = new[] { new Vector2(0, vBottom), new Vector2(0, vTop), new Vector2(1, vTop), new Vector2(1, vBottom) },
                colors32 = Enumerable.Repeat(new Color32(255, 255, 255, 255), 4).ToArray(),
                triangles = new[] { 0, 1, 2, 0, 2, 3 },
            };
            mesh.RecalculateBounds();
            return mesh;
        }

        void Point()
        {
            var (camera, player) = (Draw.View(), GTPlayer.Instance);
            if (camera == null || player == null) return;
            Ray aim;
            if (Controls.VR) aim = Finger.Aim(player);
            else
            {
                // The game hides the mouse while it turns the view.
                var mouse = Mouse.current;
                bool free = mouse != null && Cursor.lockState != CursorLockMode.Locked;
                aim = free ? camera.ScreenPointToRay(mouse.position.ReadValue()) : new Ray(camera.transform.position, camera.transform.forward);
            }

            var plane = new Plane(panel.transform.forward, panel.transform.position);
            bool click = Controls.MenuClick;
            Vector2? at = null;
            float distance = Reach * player.scale;
            if (plane.Raycast(aim, out float hit) && hit < distance)
            {
                var local = panel.transform.InverseTransformPoint(aim.GetPoint(hit));
                var place = new Vector2((local.x / PanelWidth + 0.5f) * Width, -local.y / PanelWidth * Width);
                bool inside = place.x >= 0 && place.y >= 0 && place.x < Width && place.y < visible;
                if (inside) distance = hit;
                // A drag goes on beside the panel, so a slider reaches its ends.
                if (inside || (click && lastDown)) at = place;
                pointer.localPosition = new Vector3(local.x, local.y, -0.001f);
                pointer.gameObject.SetActive(inside);
            }
            else pointer.gameObject.SetActive(false);

            ray.Begin();
            if (Controls.VR)
                ray.Add(pointer.gameObject.activeSelf ? Color.white : new Color(1, 1, 1, 0.35f), 0.003f * player.scale, false,
                    aim.GetPoint(Mathf.Min(Finger.Length * player.scale, distance)), aim.GetPoint(distance));
            ray.End();
            Report(at, click);
        }

        bool lastDown;

        /// <summary>A press or a release goes out at once, everything else at most sixty times a second.</summary>
        void Report(Vector2? at, bool click)
        {
            // A press next to the panel is none of its business.
            bool down = click && (lastDown || (at.HasValue && !blocked));
            blocked = click && !down;
            scrolled += Controls.MenuScroll;
            bool changed = down != lastDown;
            if (!changed && Time.unscaledTime < nextPoint) return;
            var place = at.HasValue ? new JArray(Math.Round(at.Value.x, 1), Math.Round(at.Value.y, 1)) : null;
            string point = place?.ToString(Newtonsoft.Json.Formatting.None);
            if (!changed && point == lastPoint && scrolled == 0) return;
            nextPoint = Time.unscaledTime + PointInterval;
            send(new JObject { ["type"] = "pointer", ["at"] = place, ["down"] = down, ["scroll"] = scrolled });
            (lastDown, lastPoint, scrolled) = (down, point, 0);
        }

        bool blocked;

        void Close()
        {
            open = Controls.MenuOpen = lastDown = blocked = false;
            lastPoint = null;
            scrolled = 0;
            Release();
            shown = 0;
            visible = Height;
            if (mark != null) Object.Destroy(mark);
            if (panel != null)
            {
                foreach (var filter in panel.GetComponentsInChildren<MeshFilter>(true)) Object.Destroy(filter.mesh);
                Object.Destroy(panel);
            }
            if (picture != null) Object.Destroy(picture);
            if (texture != null) Object.Destroy(texture);
            (panel, pointer, picture, mark, texture) = (null, null, null, null, null);
            ray.Clear();
        }

        public override void Restore()
        {
            if (open) send(new JObject { ["type"] = "menu", ["open"] = false });
            Disconnected();
        }
    }
}
