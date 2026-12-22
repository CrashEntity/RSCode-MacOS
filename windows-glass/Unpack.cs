using System;
using System.IO;
using System.IO.Compression;
using System.Reflection;
using System.Windows.Forms;

class Unpack {
    [STAThread]
    static void Main() {
        using (var dialog = new FolderBrowserDialog()) {
            dialog.Description = "RSCode-MacOS 0.1.0 — выберите папку для распаковки portable-версии";
            if (dialog.ShowDialog() != DialogResult.OK) return;
            try {
                string dest = Path.Combine(dialog.SelectedPath, "RSCode-MacOS-0.1.0");
                if (Directory.Exists(dest) || File.Exists(dest))
                    throw new IOException("Такая папка уже существует. Выберите другое расположение.");
                using (var stream = Assembly.GetExecutingAssembly().GetManifestResourceStream("portable.zip"))
                using (var zip = new ZipArchive(stream, ZipArchiveMode.Read)) {
                    zip.ExtractToDirectory(dest);
                }
                MessageBox.Show("Распаковка завершена. Запустите " + Path.Combine(dest, "RSCode-MacOS.exe"), "RSCode-MacOS");
            } catch (Exception ex) {
                MessageBox.Show(ex.Message, "RSCode-MacOS", MessageBoxButtons.OK, MessageBoxIcon.Error);
                Environment.ExitCode = 1;
            }
        }
    }
}
