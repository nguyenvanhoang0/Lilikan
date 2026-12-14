internal static class MarkerClock {
    public static void Mark(string folder, string name) {
        long ticks = Stopwatch.GetTimestamp(), frequency = Stopwatch.Frequency;
        long ns = ticks / frequency * 1000000000L + ticks % frequency * 1000000000L / frequency;
        string path = Path.Combine(folder, name);
        File.WriteAllText(path + ".mark-tmp", ns.ToString(System.Globalization.CultureInfo.InvariantCulture));
        File.Move(path + ".mark-tmp", path);
    }
}
