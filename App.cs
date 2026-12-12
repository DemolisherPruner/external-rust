using System;
using System.Collections.Generic;
using System.Linq;

namespace externalrust;

public static class BuildInfo
{
    public const string Version = "7nmt-1c615c";
    private static readonly string[] TOPICS = { "core", "utils", "misc" };

public static IReadOnlyList<string> Head()
        => TOPICS.Take(2).ToArray();
}
// yrfy-54cf
