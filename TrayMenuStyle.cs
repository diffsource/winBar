internal static class TrayMenuStyle
{
    static readonly HashSet<ToolStripDropDown> rounded = [];
    // Shared: the power and tray menus are rebuilt on every open, a Font per menu leaked GDI handles.
    static readonly Font MenuFont = new("Segoe UI", 10);

    public static void Apply(ContextMenuStrip menu) => Apply(menu, GlassColors.Default);

    public static void Apply(ContextMenuStrip menu, StackFolderPalette palette) =>
        Apply(menu, GlassColors.For(palette));

    static void Apply(ContextMenuStrip menu, GlassColors colors)
    {
        menu.RenderMode = ToolStripRenderMode.Professional;
        menu.Renderer = new GlassMenuRenderer(colors);
        menu.BackColor = colors.Background;
        menu.ForeColor = colors.Foreground;
        menu.Font = MenuFont;
        menu.Padding = new Padding(7);
        menu.ShowImageMargin = false;
        menu.ShowCheckMargin = true;
        Round(menu);
        menu.Opening += (_, _) => Refresh(menu, colors);
    }

    public static void Refresh(ContextMenuStrip menu) => Refresh(menu, GlassColors.Default);

    static void Refresh(ContextMenuStrip menu, GlassColors colors) => StyleChildren(menu.Items, colors);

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

    static void StyleChildren(ToolStripItemCollection items, GlassColors colors)
    {
        foreach (ToolStripItem item in items)
        {
            item.Padding = new Padding(9, 5, 11, 5);
            item.ForeColor = colors.Foreground;
            if (item is ToolStripMenuItem child)
            {
                child.DropDown.BackColor = colors.Background;
                child.DropDown.ForeColor = colors.Foreground;
                child.DropDown.Padding = new Padding(7);
                child.DropDown.Renderer = new GlassMenuRenderer(colors);
                Round(child.DropDown);
                StyleChildren(child.DropDownItems, colors);
            }
        }
    }

    sealed class GlassMenuRenderer : ToolStripProfessionalRenderer
    {
        readonly GlassColors colors;
        public GlassMenuRenderer(GlassColors colors) : base(colors) { this.colors = colors; RoundedEdges = true; }
        protected override void OnRenderToolStripBorder(ToolStripRenderEventArgs e)
        {
            using var pen = new Pen(colors.Border);
            using var path = Ui.Rounded(new RectangleF(0, 0, e.ToolStrip.Width - 1, e.ToolStrip.Height - 1), 10);
            e.Graphics.SmoothingMode = System.Drawing.Drawing2D.SmoothingMode.AntiAlias;
            e.Graphics.DrawPath(pen, path);
        }
        protected override void OnRenderImageMargin(ToolStripRenderEventArgs e) { }
        protected override void OnRenderSeparator(ToolStripSeparatorRenderEventArgs e)
        {
            using var pen = new Pen(colors.Separator);
            e.Graphics.DrawLine(pen, 13, e.Item.Height / 2, e.Item.Width - 13, e.Item.Height / 2);
        }
    }

    sealed class GlassColors : ProfessionalColorTable
    {
        public static readonly GlassColors Default = new(Color.FromArgb(234, 242, 251),
            Color.FromArgb(31, 51, 73), Color.FromArgb(202, 224, 247),
            Color.FromArgb(189, 208, 228), Color.FromArgb(202, 218, 234));

        GlassColors(Color background, Color foreground, Color hover, Color border, Color separator)
        { Background = background; Foreground = foreground; Hover = hover; Border = border; Separator = separator; }

        public Color Background { get; }
        public Color Foreground { get; }
        public Color Hover { get; }
        public Color Border { get; }
        public Color Separator { get; }

        public static GlassColors For(StackFolderPalette palette)
        {
            var hover = Color.FromArgb(
                (palette.Surface.R * 3 + palette.Folder.R) / 4,
                (palette.Surface.G * 3 + palette.Folder.G) / 4,
                (palette.Surface.B * 3 + palette.Folder.B) / 4);
            return new GlassColors(palette.Surface, palette.Text, hover, palette.Edge, palette.Edge);
        }

        public override Color ToolStripDropDownBackground => Background;
        public override Color ImageMarginGradientBegin => Background;
        public override Color ImageMarginGradientMiddle => Background;
        public override Color ImageMarginGradientEnd => Background;
        public override Color MenuItemSelected => Hover;
        public override Color MenuItemSelectedGradientBegin => Hover;
        public override Color MenuItemSelectedGradientEnd => Hover;
        public override Color MenuItemBorder => Border;
        public override Color MenuItemPressedGradientBegin => Hover;
        public override Color MenuItemPressedGradientEnd => Hover;
        public override Color CheckBackground => Hover;
        public override Color CheckSelectedBackground => Hover;
    }
}
