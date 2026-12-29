// Stands in for the game: runs the agent's real pipe code and echoes each command back.
using System.Text.Json;
using QuietAgent;

var pipes = new Pipes();
int greeted = 0;
var deadline = DateTime.UtcNow.AddSeconds(50);
while (DateTime.UtcNow < deadline)
{
    if (pipes.Connected && greeted != pipes.Session)
    {
        greeted = pipes.Session;
        pipes.Send("""{"type":"hello","protocol":1,"agent_version":"0.1.0","game_version":"test","unity_version":"test"}""");
    }
    while (pipes.TryReceive(out var line))
    {
        pipes.Send(JsonSerializer.Serialize(new { type = "log", level = "echo", message = line }));
        if (!line.Contains("\"unload\"")) continue;
        pipes.Send("""{"type":"bye"}""");
        pipes.Stop();
        Thread.Sleep(300);
        return;
    }
    Thread.Sleep(5);
}
