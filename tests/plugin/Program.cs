using System;
using System.Collections.Generic;
using System.IO;
using ZorDuzd;

// key, aircraftName, expected MOZA ID: read from the game and mod files on 2026-12-25.
(string key, string name, string id)[] aircraft =
{
    ("AttackHelo1", "SAH-46 Chicane", "NO_SAH46_Chicane_UH-1H"),
    ("CAS1", "A-19 Brawler", "NO_A19_Brawler_P-51D"),
    ("CargoJet1", "C-75 Mercator", "NO_C75_Mercator_F-16C_50"),
    ("COIN", "CI-22 Cricket", "NO_CI22_Cricket_P-51D"),
    ("Darkreach", "SFB-81", "NO_SFB81_Darkreach_F-16C_50"),
    ("EW1", "EW-1 Medusa", "NO_EW25_Medusa_F-16C_50"),
    ("FastBomber1", "FastBomber1", "NO_AB4_Alkyon_F-16C_50"),
    ("Multirole1", "KR-67 Ifrit", "NO_KR67_Ifrit_F-16C_50"),
    ("QuadVTOL1", "VL-49 Tarantula", "NO_VL49_Tarantula_P-51D"),
    ("Fighter1", "FS-12 Revoker", "NO_FS12_Revoker_F-16C_50"),
    ("SmallFighter1", "FS-20 Vortex", "NO_FS20_Vortex_F-16C_50"),
    ("trainer", "T/A-30 Compass", "NO_TA30_Compass_F-16C_50"),
    ("UCAV1", "Q-4D Hammerhead", "NO_Q4D_Hammerhead_F-16C_50"),
    ("UtilityHelo1", "UH-90 Ibis", "NO_UH90_Ibis_UH-1H"),
    ("VTOLTrainer1", "VT-7 Vagrant", "NO_VT7_Vagrant_F-16C_50"),
    ("Aryx_Interceptor1", "FS-41 Eclipse", "NO_FS41_Eclipse_F-16C_50"),
    ("Aryx_CargoPlane1", "MC-260 Chimera", "NO_MC260_Chimera_F-16C_50"),
    ("A55BEvictor_Local", "HeavyAttacker1", "NO_A55B_Evictor_F-16C_50"),
    ("F85C", "FS-12 Revoker", "NO_FS85C_Bullshark_F-16C_50"),
    ("NukeOps_Huntsmen", "FR-80 Huntsman", "NO_FR80_Huntsman_F-16C_50"),
    ("SuperBuccaneerS1A_Local", "Super Buccaneer S.1A", "NO_SB3_SuperBuccaneer_F-16C_50"),
    ("1509_palafighter1", "KR-33 Agni", "NO_KR33_Agni_F-16C_50"),
    ("Aryx_F16M_KingViper", "F-16M King Viper", "NO_F16_Mod_F-16C_50"),
    ("Aryx_F22E_StrikeRaptor", "F-22E Strike Raptor", "NO_F22E_StrikeRaptor_F-16C_50"),
    ("Aryx_LightFighter1", "F-99 Shrike", "NO_F99_Shrike_Mod_F-16C_50"),
    ("Aryx_PropAttacker1", "OA-27 Cavalier", "NO_OA27_Cavalier_P-51D"),
    ("Aryx_LightHelicopter1", "RAH-72 Knockout", "NO_RAH72_Knockout_Mod_UH-1H"),
    ("P_Trisurface1", "FS-3 Ternion", "NO_FS3_Ternion_F-16C_50"),
    ("AH31_Kukri", "AH-31 Kukri", "NO_AH31_Kukri_UH-1H"),
    ("PB22Trident", "PB22Trident", "NO_PB22_Trident_F-16C_50"),
    ("JP_FS20_CTOL", "FS-20C Vortex", "NO_FS20C_Vortex_F-16C_50"),
    ("JP_FS20_T", "FS-20T Vortex", "NO_FS20T_Vortex_F-16C_50"),
    ("JP_FS20_NA", "FS-20NA Night Attack", "NO_FS20NA_NightAttack_F-16C_50"),
    ("JP_FS20_A", "FS-20A Vortex", "NO_FS20A_Vortex_F-16C_50"),
    ("JP_FQ20_A", "FQ-20A", "NO_FQ20A_F-16C_50"),
    ("JP_FS20_CHS", "FS-20CHS Vortex", "NO_FS20CHS_Vortex_F-16C_50"),
    ("JP_FS20_AHS", "FS-20AHS Vortex", "NO_FS20AHS_Vortex_F-16C_50"),
    ("JP_FS20_E", "FS-20E Strike Vortex", "NO_FS20E_StrikeVortex_F-16C_50"),
    ("JP_FS20_EX", "FS-20EX", "NO_FS20EX_F-16C_50"),
    ("JP_EF20_G", "E/F-20G", "NO_EF20G_F-16C_50")
};

string[] lines = File.ReadAllLines(args[0]);
HashSet<string> keys = AircraftKeyMap.ParseKeys(lines);
var ids = new Dictionary<string, string>();
foreach (string line in lines)
{
    string[] q = line.Split('"');
    if (q.Length == 5 && !line.StartsWith("#")) ids.Add(q[1].ToLowerInvariant(), q[3]);
}
var none = new HashSet<string>();
int failed = 0;
void Check(bool ok, string what) { if (!ok) { failed++; Console.WriteLine("FAIL " + what); } }

Check(keys.SetEquals(ids.Keys), "parsed keys differ from the file's lines");
foreach (var a in aircraft)
{
    string sent = AircraftKeyMap.Choose(a.key, a.name, none, keys);
    Check(sent == a.key, $"{a.key}: sent {sent}");
    Check(ids.GetValueOrDefault(sent.ToLowerInvariant()) == a.id, $"{a.key}: wrong ID");
    // Unknown key, or no key: must behave like the old builds.
    Check(AircraftKeyMap.Choose("not_in_config", a.name, none, keys) == a.name, $"{a.name}: fallback");
}
Check(AircraftKeyMap.Choose(null, "FS-12 Revoker", none, keys) == "FS-12 Revoker", "null key");
Check(AircraftKeyMap.Choose("", "FS-12 Revoker", none, keys) == "FS-12 Revoker", "empty key");
Check(AircraftKeyMap.Choose("moza", "X", none, AircraftKeyMap.ParseKeys(new[] { "[ports]", "moza = 1", "[aircraft_mapping]", "# \"moza\" = \"y\"", "A = 'b'" })) == "X", "ports and comments ignored");
HashSet<string> byName = AircraftKeyMap.ParseKeys(new[] { "[aircraft_mapping]", "\"FS-12 Revoker\" = \"mine\"" });
HashSet<string> byKey = AircraftKeyMap.ParseKeys(new[] { "[aircraft_mapping]", "\"Fighter1\" = \"mine\"" });
Check(AircraftKeyMap.Choose("Fighter1", "FS-12 Revoker", byName, keys) == "FS-12 Revoker", "user's name line wins");
Check(AircraftKeyMap.Choose("Fighter1", "FS-12 Revoker", byKey, keys) == "Fighter1", "user's key line wins");
Check(AircraftKeyMap.ReadKeys("no-such-file.cfg").Count == 0, "missing user file");
Console.WriteLine(failed == 0 ? $"PASSED: {aircraft.Length} aircraft, {keys.Count} config lines" : $"{failed} FAILED");
return failed == 0 ? 0 : 1;
