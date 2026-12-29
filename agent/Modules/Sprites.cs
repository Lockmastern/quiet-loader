using System.Collections.Generic;
using UnityEngine;

namespace QuietAgent.Modules
{
    /// <summary>Flat shapes that stay in view, such as cards, dots and arrows. Reused from frame to frame.</summary>
    sealed class Sprites
    {
        /// <summary>How far away they are, in meters.</summary>
        public const float Distance = 1.5f;
        static readonly int ColorId = Shader.PropertyToID("_Color");

        readonly Texture2D texture;
        readonly int queue;
        readonly List<MeshRenderer> shapes = new List<MeshRenderer>();
        readonly MaterialPropertyBlock block = new MaterialPropertyBlock();
        Material material;
        int used;

        /// <summary>Shapes with a higher <paramref name="queue"/> cover the others. The menu has 4000.</summary>
        public Sprites(int queue, Texture2D texture = null) => (this.queue, this.texture) = (queue, texture);

        /// <summary>
        /// A place near the edge of the view, where -1 and 1 are the sides. In a headset it is
        /// closer to the middle, because the edges of the lenses are blurry.
        /// </summary>
        public static Vector2 Corner(Camera camera, float x, float y)
        {
            if (Controls.VR) return new Vector2(x * 0.62f, y * 0.45f);
            float height = Mathf.Tan(camera.fieldOfView * Mathf.Deg2Rad / 2) * Distance * 0.93f;
            return new Vector2(x * height * camera.aspect, y * height);
        }

        public void Begin() => used = 0;

        public void Add(Camera camera, Color color, Vector2 place, Vector2 size, float angle = 0)
        {
            if (material == null)
            {
                material = Draw.Material(Color.white);
                material.mainTexture = texture;
                material.renderQueue = queue;
            }
            if (used == shapes.Count) shapes.Add(null);
            var shape = shapes[used];
            if (shape == null)
            {
                var host = GameObject.CreatePrimitive(PrimitiveType.Quad);
                host.name = "QuietSprite";
                Object.DestroyImmediate(host.GetComponent<Collider>());
                shapes[used] = shape = host.GetComponent<MeshRenderer>();
                shape.sharedMaterial = material;
            }
            used++;
            shape.enabled = true;
            // Attached to the view, so it does not lag behind in VR.
            var at = shape.transform;
            if (at.parent != camera.transform) at.SetParent(camera.transform, false);
            at.localPosition = new Vector3(place.x, place.y, Distance);
            at.localRotation = Quaternion.Euler(0, 0, angle);
            at.localScale = new Vector3(size.x, size.y, 1);
            block.SetColor(ColorId, color);
            shape.SetPropertyBlock(block);
        }

        public void End()
        {
            for (int i = used; i < shapes.Count; i++)
                if (shapes[i] != null) shapes[i].enabled = false;
        }

        public void Clear()
        {
            foreach (var shape in shapes)
                if (shape != null) Object.Destroy(shape.gameObject);
            shapes.Clear();
            if (material != null) Object.Destroy(material);
            material = null;
        }
    }
}
