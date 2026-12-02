internal static class TrayMenuStyle
{
    static readonly HashSet<ToolStripDropDown> rounded = [];
    // Shared: the power and tray menus are rebuilt on every open, a Font per menu leaked GDI handles.
    static readonly Font MenuFont = new("Segoe UI", 10);

    public static void Apply(ContextMenuStrip menu)
    {
        menu.RenderMode = ToolStripRenderMode.Professional;
        menu.Renderer = new GlassMenuRenderer();
        menu.BackColor = Color.FromArgb(234, 242, 251);
        menu.ForeColor = Color.FromArgb(31, 51, 73);
        menu.Font = MenuFont;
        menu.Padding = new Padding(7);
        menu.ShowImageMargin = false;
        menu.ShowCheckMargin = true;
        Round(menu);
        menu.Opening += (_, _) => Refresh(menu);
    }

    public static void Refresh(ContextMenuStrip menu) => StyleChildren(menu.Items);

    static void Round(ToolStripDropDown menu)
    {
        if (!rounded.Add(menu)) return;
        // Menus built per click are disposed on close; without this the static set kept them
        // (and their regions and renderers) alive for the whole session.
        menu.Disposed += (_, _) =>
        {
            rounded.Remove(menu);
            var region = menu.Region;
            menu.Region = null;
            region?.Dispose();
        };
        menu.DropShadowEnabled = true;
        menu.SizeChanged += (_, _) =>
        {
            if (menu.Width < 16 || menu.Height < 16) return;
            using var path = Ui.Rounded(new RectangleF(0, 0, menu.Width, menu.Height), 10);
            var previous = menu.Region;
            menu.Region = new Region(path);
            previous?.Dispose();
        };
    }

    static void StyleChildren(ToolStripItemCollection items)
    {
        foreach (ToolStripItem item in items)
        {
            item.Padding = new Padding(9, 5, 11, 5);
            if (item is ToolStripMenuItem child)
            {
                child.DropDown.BackColor = Color.FromArgb(234, 242, 251);
                child.DropDown.ForeColor = Color.FromArgb(31, 51, 73);
                child.DropDown.Padding = new Padding(7);
                child.DropDown.Renderer = new GlassMenuRenderer();
                Round(child.DropDown);
                StyleChildren(child.DropDownItems);
            }
        }
    }

    sealed class GlassMenuRenderer : ToolStripProfessionalRenderer
    {
        public GlassMenuRenderer() : base(new GlassColors()) { RoundedEdges = true; }
        protected override void OnRenderToolStripBorder(ToolStripRenderEventArgs e)
        {
            using var pen = new Pen(Color.FromArgb(189, 208, 228));
            using var path = Ui.Rounded(new RectangleF(0, 0, e.ToolStrip.Width - 1, e.ToolStrip.Height - 1), 10);
            e.Graphics.SmoothingMode = System.Drawing.Drawing2D.SmoothingMode.AntiAlias;
            e.Graphics.DrawPath(pen, path);
        }
        protected override void OnRenderImageMargin(ToolStripRenderEventArgs e) { }
        protected override void OnRenderSeparator(ToolStripSeparatorRenderEventArgs e)
        {
            using var pen = new Pen(Color.FromArgb(202, 218, 234));
            e.Graphics.DrawLine(pen, 13, e.Item.Height / 2, e.Item.Width - 13, e.Item.Height / 2);
        }
    }

    sealed class GlassColors : ProfessionalColorTable
    {
        readonly Color baseColor = Color.FromArgb(234, 242, 251);
        readonly Color hover = Color.FromArgb(202, 224, 247);
        public override Color ToolStripDropDownBackground => baseColor;
        public override Color ImageMarginGradientBegin => baseColor;
        public override Color ImageMarginGradientMiddle => baseColor;
        public override Color ImageMarginGradientEnd => baseColor;
        public override Color MenuItemSelected => hover;
        public override Color MenuItemSelectedGradientBegin => hover;
        public override Color MenuItemSelectedGradientEnd => hover;
        public override Color MenuItemBorder => Color.FromArgb(154, 191, 228);
        public override Color MenuItemPressedGradientBegin => hover;
        public override Color MenuItemPressedGradientEnd => hover;
        public override Color CheckBackground => Color.FromArgb(160, 200, 240);
        public override Color CheckSelectedBackground => Color.FromArgb(137, 187, 235);
    }
}
