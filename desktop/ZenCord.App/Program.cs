using System.Text;
using ZenCord.Core;

namespace ZenCord.Desktop;

internal static class Program
{
    [STAThread]
    private static int Main(string[] args)
    {
        if (args.Length == 1 && args[0] == "--self-test")
        {
            var result = Migration.Parse(Encoding.UTF8.GetBytes("""{"plugins":{"CallTimer":{"enabled":true}}}"""));
            return result.Enabled == 1 && result.Rows[0].Target == "call-timer" ? 0 : 1;
        }
        ApplicationConfiguration.Initialize();
        Application.Run(new MainWindow());
        return 0;
    }
}
