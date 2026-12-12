using System.Diagnostics;
using System.Drawing;
using System.Text;
using System.Text.Json;
using ZenCord.Core;

namespace ZenCord.Desktop;

internal sealed class MainWindow : Form
{
    private const string ReleaseUrl = "https://github.com/zenmeowt/ZenCord/releases";
    private readonly Button _import = new() { Text = "Import settings.json", AutoSize = true };
    private readonly Button _export = new() { Text = "Export migration plan", AutoSize = true, Enabled = false };
    private readonly Button _release = new() { Text = "View releases", AutoSize = true };
    private readonly ComboBox _filter = new() { DropDownStyle = ComboBoxStyle.DropDownList, Width = 200 };
    private readonly Label _summary = new() { AutoSize = true, Text = "No settings imported." };
    private readonly DataGridView _grid = new();
    private MigrationReport? _report;

    public MainWindow()
    {
        Text = "ZenCord Desktop — Experimental migration preview";
        StartPosition = FormStartPosition.CenterScreen;
        MinimumSize = new Size(750, 480);
        ClientSize = new Size(1110, 720);
        Font = new Font("Segoe UI", 10F);
        BackColor = Color.FromArgb(23, 24, 31);
        ForeColor = Color.FromArgb(235, 236, 242);
        AutoScaleMode = AutoScaleMode.Dpi;

        var layout = new TableLayoutPanel { Dock = DockStyle.Fill, Padding = new Padding(22), ColumnCount = 1, RowCount = 5 };
        layout.RowStyles.Add(new RowStyle(SizeType.AutoSize));
        layout.RowStyles.Add(new RowStyle(SizeType.AutoSize));
        layout.RowStyles.Add(new RowStyle(SizeType.AutoSize));
        layout.RowStyles.Add(new RowStyle(SizeType.Percent, 100));
        layout.RowStyles.Add(new RowStyle(SizeType.AutoSize));
        Controls.Add(layout);

        var title = new Label { Text = "ZenCord  /  Desktop", Font = new Font(Font.FontFamily, 22, FontStyle.Bold), AutoSize = true, Margin = new Padding(0, 0, 0, 8) };
        layout.Controls.Add(title, 0, 0);
        var warning = new Label {
            Text = "MIGRATION PREVIEW — does not modify Discord, load plugins or require Sunbird.",
            AutoSize = true, ForeColor = Color.FromArgb(255, 209, 130), Margin = new Padding(0, 0, 0, 12)
        };
        layout.Controls.Add(warning, 0, 1);

        var actions = new FlowLayoutPanel { Dock = DockStyle.Fill, AutoSize = true, WrapContents = true, Padding = new Padding(0, 4, 0, 8) };
        foreach (var b in new[] { _import, _export, _release }) {
            b.FlatStyle = FlatStyle.Flat;
            b.BackColor = Color.FromArgb(53, 55, 78);
            b.ForeColor = ForeColor;
            b.Padding = new Padding(6);
        }
        _filter.Items.AddRange(new object[] { "Enabled", "All", "Upstream candidates", "Partial replacements", "Unmapped", "Review required", "Infrastructure" });
        _filter.SelectedIndex = 0;
        _filter.AccessibleName = "Plugin status filter";
        actions.Controls.AddRange(new Control[] { _import, _export, _release, _filter });
        layout.Controls.Add(actions, 0, 2);

        _grid.Dock = DockStyle.Fill;
        _grid.ReadOnly = true;
        _grid.AllowUserToAddRows = false;
        _grid.AllowUserToDeleteRows = false;
        _grid.AllowUserToResizeRows = false;
        _grid.RowHeadersVisible = false;
        _grid.SelectionMode = DataGridViewSelectionMode.FullRowSelect;
        _grid.MultiSelect = false;
        _grid.AutoSizeColumnsMode = DataGridViewAutoSizeColumnsMode.Fill;
        _grid.AutoSizeRowsMode = DataGridViewAutoSizeRowsMode.AllCells;
        _grid.BackgroundColor = BackColor;
        _grid.BorderStyle = BorderStyle.None;
        _grid.GridColor = Color.FromArgb(60, 62, 76);
        _grid.EnableHeadersVisualStyles = false;
        _grid.ColumnHeadersDefaultCellStyle.BackColor = Color.FromArgb(45, 47, 64);
        _grid.ColumnHeadersDefaultCellStyle.ForeColor = Color.White;
        _grid.DefaultCellStyle.BackColor = Color.FromArgb(32, 34, 43);
        _grid.DefaultCellStyle.ForeColor = ForeColor;
        _grid.DefaultCellStyle.SelectionBackColor = Color.FromArgb(79, 68, 145);
        _grid.DefaultCellStyle.SelectionForeColor = Color.White;
        _grid.DefaultCellStyle.WrapMode = DataGridViewTriState.True;
        AddColumn("Plugin", 24);
        AddColumn("Enabled", 10);
        AddColumn("Status", 20);
        AddColumn("Target", 22);
        AddColumn("Notes", 44);
        layout.Controls.Add(_grid, 0, 3);

        _summary.Padding = new Padding(0, 8, 0, 0);
        _summary.AccessibleName = "Import summary";
        layout.Controls.Add(_summary, 0, 4);

        _import.Click += async (_, _) => await ImportAsync();
        _export.Click += (_, _) => Export();
        _filter.SelectedIndexChanged += (_, _) => Render();
        _release.Click += (_, _) => {
            try { Process.Start(new ProcessStartInfo(ReleaseUrl) { UseShellExecute = true }); }
            catch (Exception) { MessageBox.Show(this, "Could not open the release page.", "ZenCord"); }
        };
    }

    private void AddColumn(string title, float weight) => _grid.Columns.Add(new DataGridViewTextBoxColumn {
        HeaderText = title, FillWeight = weight, MinimumWidth = 58, SortMode = DataGridViewColumnSortMode.NotSortable
    });

    private async Task ImportAsync()
    {
        using var dialog = new OpenFileDialog {
            Title = "Choose your Vencord settings file", Filter = "JSON files (*.json)|*.json",
            CheckFileExists = true, Multiselect = false, RestoreDirectory = true
        };
        if (dialog.ShowDialog(this) != DialogResult.OK) return;

        _import.Enabled = _export.Enabled = false;
        _report = null;
        Render();
        _summary.Text = "Reading locally…";
        try {
            var report = await Task.Run(() => Migration.ReadFile(dialog.FileName));
            if (IsDisposed) return;
            _report = report;
            _export.Enabled = true;
            Render();
        }
        catch (Exception error) when (error is IOException or UnauthorizedAccessException or JsonException or InvalidDataException) {
            if (!IsDisposed) _summary.Text = "Import failed. Select a valid Vencord settings JSON file (2 MiB maximum).";
        }
        finally { if (!IsDisposed) _import.Enabled = true; }
    }

    private void Render()
    {
        _grid.Rows.Clear();
        if (_report is null) return;
        IEnumerable<PluginRow> rows = _report.Rows;
        rows = _filter.SelectedIndex switch {
            0 => rows.Where(row => row.Enabled),
            2 => rows.Where(row => row.Status == "upstream-candidate"),
            3 => rows.Where(row => row.Status == "partial"),
            4 => rows.Where(row => row.Status == "unmapped"),
            5 => rows.Where(row => row.Status == "review-required"),
            6 => rows.Where(row => row.Status == "infrastructure"),
            _ => rows
        };
        var shown = rows.ToArray();
        foreach (var row in shown)
            _grid.Rows.Add(row.Name, row.Enabled ? "Yes" : "No", row.Status, row.Target ?? "—", row.Note);
        _summary.Text = $"{_report.Total} entries  •  {_report.Enabled} enabled  •  {_report.Disabled} disabled  •  {shown.Length} shown  •  local only";
    }

    private void Export()
    {
        if (_report is null) return;
        using var dialog = new SaveFileDialog {
            Title = "Export a new sanitized migration report",
            FileName = "zencord-migration.json", Filter = "JSON files (*.json)|*.json",
            DefaultExt = "json", AddExtension = true, OverwritePrompt = false, RestoreDirectory = true
        };
        if (dialog.ShowDialog(this) != DialogResult.OK) return;
        try {
            using var stream = new FileStream(dialog.FileName, FileMode.CreateNew, FileAccess.Write, FileShare.None);
            using var writer = new StreamWriter(stream, new UTF8Encoding(false));
            writer.Write(Migration.Export(_report));
            MessageBox.Show(this, "Report exported. It contains plugin names and compatibility notes only.", "ZenCord");
        }
        catch (Exception error) when (error is IOException or UnauthorizedAccessException) {
            MessageBox.Show(this, "Could not create the report. Choose a new filename in a writable folder. Existing files are never overwritten.", "ZenCord");
        }
    }
}
