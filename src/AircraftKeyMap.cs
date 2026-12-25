using System;
using System.Collections.Generic;
using System.IO;

namespace ZorDuzd;

// Chooses which identifier to send to DCS.exe as the aircraft name. aircraftName is not unique (the FS-85C
// Bullshark mod reports "FS-12 Revoker"), jsonKey is: the game looks aircraft up by it. DCS.exe only knows the
// left-hand sides in its two config files (see src/settings.rs), so the key is sent only if one has a line for it.
// No Unity types here, so it can be tested without the game.
public static class AircraftKeyMap
{
    public const string DefaultsFile = "aircraft_defaults.cfg"; // shipped, replaced by updates
    public const string UserFile = "zorduzd-eran.cfg"; // in BepInEx/config, its lines win

    // Lowercased left-hand sides of [aircraft_mapping]. Reads the simple `"name" = "id"` lines the file uses.
    public static HashSet<string> ParseKeys(IEnumerable<string> lines)
    {
        var keys = new HashSet<string>();
        bool inMapping = false;
        foreach (string raw in lines)
        {
            string line = raw.Trim();
            if (line.StartsWith("["))
            {
                inMapping = line.StartsWith("[aircraft_mapping]");
                continue;
            }
            if (!inMapping || line.Length == 0 || line[0] == '#')
            {
                continue;
            }
            string key;
            if (line[0] == '"' || line[0] == '\'')
            {
                int end = line.IndexOf(line[0], 1);
                if (end < 0 || !line.Substring(end + 1).TrimStart().StartsWith("="))
                {
                    continue;
                }
                key = line.Substring(1, end - 1);
            }
            else
            {
                int eq = line.IndexOf('=');
                if (eq < 0)
                {
                    continue;
                }
                key = line.Substring(0, eq);
            }
            keys.Add(key.Trim().ToLowerInvariant());
        }
        return keys;
    }

    // A user's line wins, even one that uses the name while the shipped list has the key.
    public static string Choose(string jsonKey, string aircraftName, HashSet<string> user, HashSet<string> defaults)
    {
        if (Has(user, jsonKey))
        {
            return jsonKey;
        }
        if (Has(user, aircraftName))
        {
            return aircraftName;
        }
        return Has(defaults, jsonKey) ? jsonKey : aircraftName;
    }

    private static bool Has(HashSet<string> keys, string value)
    {
        return !string.IsNullOrWhiteSpace(value) && keys.Contains(value.Trim().ToLowerInvariant());
    }

    // No file means no lines: the user's file does not exist before DCS.exe first ran.
    public static HashSet<string> ReadKeys(string path)
    {
        return path != null && File.Exists(path) ? ParseKeys(File.ReadLines(path)) : new HashSet<string>();
    }

    public static string FindDefaults(string pluginDir)
    {
        string[] files = Directory.GetFiles(pluginDir, DefaultsFile, SearchOption.AllDirectories);
        return files.Length > 0 ? files[0] : null;
    }
}
