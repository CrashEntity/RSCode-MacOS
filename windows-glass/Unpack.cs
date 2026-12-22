using System;
using System.IO;
using System.IO.Compression;
using System.Reflection;
using System.Drawing;
using System.ComponentModel;
using System.Windows.Forms;
using Microsoft.Win32;

class Unpack : Form {
    const string NameBase = "RSCode-MacOS";
    const string Folder = "RSCode-MacOS-0.1.0";
    readonly TextBox parent = new TextBox();
    readonly CheckBox desktop = new CheckBox();
    readonly CheckBox menu = new CheckBox();
    readonly Button start = new Button();
    readonly Button browse = new Button();
    readonly ProgressBar progress = new ProgressBar();
    bool busy;

    [STAThread]
    static void Main() {
        Application.EnableVisualStyles();
        Application.SetCompatibleTextRenderingDefault(false);
        Application.Run(new Unpack());
    }

    void Place(Control c, string text, int x, int y, int w, int h) {
        c.Text = text;
        c.SetBounds(x,y,w,h);
        Controls.Add(c);
    }

    public Unpack() {
        Text = "RSCode-MacOS 0.1.0  ·  Windows x64";
        Font = new Font("Segoe UI", 10);
        AutoScaleMode = AutoScaleMode.Dpi;
        ClientSize = new Size(560,320);
        FormBorderStyle = FormBorderStyle.FixedDialog;
        MaximizeBox = false;
        StartPosition = FormStartPosition.CenterScreen;
        Place(new Label(), "Папка для распаковки", 22,18,510,25);
        Place(parent, Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"Programs"),22,46,412,30);
        Place(browse,"Обзор…",440,44,98,30);
        Place(new Label(), "В выбранной папке будет создана подпапка " + Folder + ".",22,81,520,30);
        Place(desktop,"Создать ярлык на рабочем столе",22,121,515,28);
        Place(menu,"Добавить «Открыть через RSCode-MacOS» в контекстное меню",22,154,525,28);
        Place(new Label(),"Для файлов, папок и свободного места в папке. Только для текущего пользователя.",44,186,490,48);
        Place(progress,"",22,242,516,6);
        Place(start,"Распаковать",390,264,148,36);
        AcceptButton = start;
        browse.Click += delegate {
            using (var d = new FolderBrowserDialog()) {
                d.SelectedPath = parent.Text;
                if (d.ShowDialog(this) == DialogResult.OK) parent.Text = d.SelectedPath;
            }
        };
        start.Click += delegate { BeginExtract(); };
        FormClosing += delegate(object sender, FormClosingEventArgs e) { e.Cancel = busy; };
    }

    static string Extract(string path) {
        if (String.IsNullOrWhiteSpace(path) || !Path.IsPathRooted(path))
            throw new IOException("Укажите полный путь к папке.");
        string dest = Path.Combine(Path.GetFullPath(path), Folder);
        if (Directory.Exists(dest) || File.Exists(dest))
            throw new IOException("Такая папка уже существует. Выберите другое расположение.");
        string temp = dest + "-" + Guid.NewGuid().ToString("N");
        Directory.CreateDirectory(temp);
        try {
            using (var stream = typeof(Unpack).Assembly.GetManifestResourceStream("portable.zip"))
            using (var zip = new ZipArchive(stream, ZipArchiveMode.Read))
                zip.ExtractToDirectory(temp);
            if (!File.Exists(Path.Combine(temp,NameBase+".exe"))) throw new IOException("В архиве отсутствует редактор.");
            Directory.Move(temp,dest);
        } catch {
            try { Directory.Delete(temp,true); } catch (IOException) {} catch (UnauthorizedAccessException) {}
            throw;
        }
        return Path.Combine(dest,NameBase+".exe");
    }

    static void Shortcut(string exe, string directory) {
        string link = Path.Combine(directory,NameBase+".lnk");
        if (File.Exists(link)) throw new IOException("Ярлык уже существует. Старый ярлык сохранён.");
        dynamic shell = Activator.CreateInstance(Type.GetTypeFromProgID("WScript.Shell",true));
        dynamic shortcut = shell.CreateShortcut(link);
        shortcut.TargetPath = exe;
        shortcut.WorkingDirectory = Path.GetDirectoryName(exe);
        shortcut.IconLocation = exe + ",0";
        shortcut.Save();
    }

    static string Command(string exe, string type) {
        return "\"" + exe + "\" \"" + (type.EndsWith("Background") ? "%V" : "%1") + "\"";
    }

    static void AddMenu(string exe) {
        foreach (var type in new [] { "*", "Directory", @"Directory\Background" }) {
            using (var key = Registry.CurrentUser.CreateSubKey(@"Software\Classes\" + type + @"\shell\" + NameBase)) {
                key.SetValue("", "Открыть через " + NameBase);
                key.SetValue("Icon", "\"" + exe + "\",0");
                using (var command = key.CreateSubKey("command"))
                    command.SetValue("", Command(exe,type));
            }
        }
    }

    void BeginExtract() {
        string path = parent.Text.Trim();
        busy = true;
        start.Enabled = browse.Enabled = parent.Enabled = desktop.Enabled = menu.Enabled = false;
        progress.Style = ProgressBarStyle.Marquee;
        start.Text = "Распаковка…";
        var worker = new BackgroundWorker();
        worker.DoWork += delegate(object sender, DoWorkEventArgs e) { e.Result = Extract(path); };
        worker.RunWorkerCompleted += delegate(object sender, RunWorkerCompletedEventArgs e) {
            busy = false;
            progress.Style = ProgressBarStyle.Blocks;
            if (e.Error != null) {
                start.Enabled = browse.Enabled = parent.Enabled = desktop.Enabled = menu.Enabled = true;
                start.Text = "Распаковать";
                MessageBox.Show(this,e.Error.Message,NameBase,MessageBoxButtons.OK,MessageBoxIcon.Error);
                return;
            }
            progress.Value = 100;
            string exe = (string)e.Result;
            string warnings = "";
            if (desktop.Checked) {
                try { Shortcut(exe,Environment.GetFolderPath(Environment.SpecialFolder.DesktopDirectory)); }
                catch (Exception err) { warnings += "\nЯрлык — " + err.Message; }
            }
            if (menu.Checked) {
                try { AddMenu(exe); }
                catch (Exception err) { warnings += "\nКонтекстное меню — " + err.Message; }
            }
            MessageBox.Show(this,"Распаковка завершена. Для запуска откройте\n" + exe + "\n" + warnings,
                NameBase,MessageBoxButtons.OK,warnings.Length == 0 ? MessageBoxIcon.Information : MessageBoxIcon.Warning);
            Close();
        };
        worker.RunWorkerAsync();
    }
}
