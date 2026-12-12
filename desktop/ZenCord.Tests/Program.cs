using System.Text;
using System.Text.Json;
using ZenCord.Core;

var passed = 0;
void Test(string name, Action check)
{
    check();
    Console.WriteLine("PASS " + name);
    passed++;
}
void Require(bool value) { if (!value) throw new Exception("Assertion failed"); }
MigrationReport Parse(string text) => Migration.Parse(Encoding.UTF8.GetBytes(text));
void Reject(string text) {
    try { Parse(text); }
    catch (Exception ex) when (ex is InvalidDataException or JsonException) { return; }
    throw new Exception("Invalid input accepted");
}

Test("counts, maps, and strips sensitive settings", () => {
    var report = Parse("""{"cloud":{"token":"secret"},"plugins":{"CallTimer":{"enabled":true,"format":"stopwatch","secret":"never copy"},"ImageZoom":{"enabled":false},"CommandsAPI":{"enabled":true},"DirectFileDownload":{"enabled":true}}}""");
    Require(report.Total == 4 && report.Enabled == 3 && report.Disabled == 1);
    Require(report.Rows.Single(r => r.Name == "CallTimer").Target == "call-timer");
    Require(report.Rows.Single(r => r.Name == "CommandsAPI").Status == "infrastructure");
    Require(report.Rows.Single(r => r.Name == "DirectFileDownload").Status == "partial");
    Require(!Migration.Export(report).Contains("secret"));
    Require(!Migration.Export(report).Contains("stopwatch"));
});
Test("unknown and review cases fail closed", () => {
    var report = Parse("""{"plugins":{"FakeNitro":{"enabled":true},"Unknown":{"enabled":true}}}""");
    Require(report.Rows[0].Status == "review-required");
    Require(report.Rows[1].Status == "unmapped");
});
Test("silent typing disabled internally", () => Require(Parse("""{"plugins":{"SilentTyping":{"enabled":true,"isEnabled":false}}}""").Rows[0].Note.Contains("was off")));
Test("malformed JSON", () => Reject("{"));
Test("required plugin object", () => { Reject("{}"); Reject("""{"plugins":[]}"""); });
Test("required boolean enabled", () => { Reject("""{"plugins":{"X":{"enabled":"true"}}}"""); Reject("""{"plugins":{"X":{}}}"""); });
Test("duplicate entries and fields", () => {
    Reject("""{"plugins":{},"plugins":{}}""");
    Reject("""{"plugins":{"X":{"enabled":true},"X":{"enabled":false}}}""");
    Reject("""{"plugins":{"X":{"enabled":true,"enabled":false}}}""");
});
Test("invalid plugin names", () => Reject("""{"plugins":{"<img>":{"enabled":true}}}"""));
Test("size limit", () => Reject(new string('x', Migration.MaxBytes + 1)));
Test("entry limit", () => Reject("{\"plugins\":{" + string.Join(',', Enumerable.Range(0, Migration.MaxEntries + 1).Select(i => $"\"p{i}\":{{\"enabled\":true}}")) + "}}"));
Test("UTF-8 BOM", () => Require(Parse("\ufeff{\"plugins\":{}}").Total == 0));
Test("read-only file import", () => {
    var path = Path.GetTempFileName();
    try {
        const string input = """{"plugins":{"CallTimer":{"enabled":true}}}""";
        File.WriteAllText(path, input);
        Require(Migration.ReadFile(path).Enabled == 1);
        Require(File.ReadAllText(path) == input);
    } finally { File.Delete(path); }
});
Console.WriteLine($"{passed} tests passed.");
