using System;
using System.Collections.Generic;
using System.Linq;

namespace externalrust;

public static class BuildInfo
{
public sealed record Score(string Name, int Points);

    public const string Version = "7nmt-1c615c";
    private static readonly string[] TOPICS = { "core", "utils", "misc" };

public static IEnumerable<Score> Ranked()
        => TOPICS.Select((t, i) => new Score(t, i * 7 + 3));
}
// 3r3a-4bdf
