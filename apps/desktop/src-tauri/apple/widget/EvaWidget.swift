import Darwin
import SwiftUI
import WidgetKit

struct MarkedExample: Codable, Hashable {
    let before: String
    let mark: String
    let after: String
}

struct HourPhrase: Codable, Hashable {
    let at_ms: Int64
    let hour: Int
    let phrase: String
    let meaning: String
    let when: String?
    let example: MarkedExample?
    let position: Int
    let of: Int
}

struct WidgetSnapshot: Codable {
    let entries: [HourPhrase]
}

enum SnapshotFile {
    static let folder = "/Library/Application Support/com.user.english-trainer/widget/"

    static func read() -> WidgetSnapshot? {
        guard let entry = getpwuid(getuid()), let home = entry.pointee.pw_dir else { return nil }
        let url = URL(fileURLWithPath: String(cString: home) + folder + "snapshot.json")
        guard let data = try? Data(contentsOf: url) else { return nil }
        return try? JSONDecoder().decode(WidgetSnapshot.self, from: data)
    }
}

struct EvaEntry: TimelineEntry {
    let date: Date
    let phrase: HourPhrase?
}

struct EvaProvider: TimelineProvider {
    static let sample = HourPhrase(
        at_ms: 0,
        hour: 14,
        phrase: "It turns out (that) …",
        meaning: "You found out something you didn't expect.",
        when: "You share news or a surprising result.",
        example: MarkedExample(
            before: "The bug was in the cache, not the API: ",
            mark: "it turns out",
            after: " the key was wrong."
        ),
        position: 0,
        of: 0
    )

    func placeholder(in context: Context) -> EvaEntry {
        EvaEntry(date: .now, phrase: Self.sample)
    }

    func getSnapshot(in context: Context, completion: @escaping (EvaEntry) -> Void) {
        if context.isPreview {
            completion(placeholder(in: context))
            return
        }
        let current = SnapshotFile.read()?.entries.last { Date(timeIntervalSince1970: Double($0.at_ms) / 1000) <= .now }
        completion(EvaEntry(date: .now, phrase: current))
    }

    func getTimeline(in context: Context, completion: @escaping (Timeline<EvaEntry>) -> Void) {
        let hours = SnapshotFile.read()?.entries ?? []
        let entries = hours.map { hour in
            EvaEntry(date: Date(timeIntervalSince1970: Double(hour.at_ms) / 1000), phrase: hour)
        }
        guard let last = entries.last, last.date > .now else {
            let kept = entries.last ?? EvaEntry(date: .now, phrase: nil)
            let entry = EvaEntry(date: .now, phrase: kept.phrase)
            completion(Timeline(entries: [entry], policy: .after(.now.addingTimeInterval(15 * 60))))
            return
        }
        completion(Timeline(entries: entries, policy: .atEnd))
    }
}

let sayItLink = URL(string: "english-trainer://check-in/say-it")!
let sky = Color(nsColor: NSColor(name: nil) { appearance in
    appearance.bestMatch(from: [.darkAqua, .aqua]) == .darkAqua
        ? NSColor(red: 108 / 255, green: 196 / 255, blue: 1, alpha: 1)
        : NSColor(red: 11 / 255, green: 116 / 255, blue: 222 / 255, alpha: 1)
})

struct EvaMark: View {
    var body: some View {
        ZStack {
            RoundedRectangle(cornerRadius: 5, style: .continuous)
                .fill(sky)
                .widgetAccentable()
            HStack(spacing: 3) {
                Circle().fill(.background).frame(width: 2.5, height: 2.5)
                Circle().fill(.background).frame(width: 2.5, height: 2.5)
            }
        }
        .frame(width: 14, height: 14)
    }
}

struct Pips: View {
    let position: Int
    let count: Int

    var body: some View {
        HStack(spacing: 4) {
            ForEach(0..<count, id: \.self) { index in
                Circle()
                    .fill(index == position ? AnyShapeStyle(sky) : AnyShapeStyle(.secondary.opacity(0.4)))
                    .frame(width: 5, height: 5)
                    .widgetAccentable(index == position)
            }
        }
    }
}

struct PhraseColumn: View {
    let phrase: HourPhrase

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            HStack(spacing: 6) {
                EvaMark()
                Text(String(format: "%02d:00", phrase.hour))
                    .font(.system(size: 11, weight: .medium).monospacedDigit())
                    .foregroundStyle(.secondary)
            }
            Text(phrase.phrase)
                .font(.system(size: 21, weight: .bold))
                .foregroundStyle(.primary)
                .lineLimit(2)
                .minimumScaleFactor(0.6)
                .padding(.top, 8)
            Text(phrase.meaning)
                .font(.system(size: 12))
                .foregroundStyle(.secondary)
                .lineLimit(3)
                .padding(.top, 4)
            Spacer(minLength: 6)
            HStack(spacing: 0) {
                Label("Say it", systemImage: "mic.fill")
                    .font(.system(size: 11, weight: .semibold))
                    .foregroundStyle(.secondary)
                    .widgetAccentable()
                Spacer(minLength: 4)
                if phrase.of > 0 {
                    Pips(position: phrase.position, count: phrase.of)
                }
            }
        }
    }
}

struct MarkedText: View {
    let example: MarkedExample

    var text: AttributedString {
        var before = AttributedString(example.before)
        var mark = AttributedString(example.mark)
        let after = AttributedString(example.after)
        mark.font = .system(size: 12, weight: .bold)
        mark.backgroundColor = Color.primary.opacity(0.16)
        before.append(mark)
        before.append(after)
        return before
    }

    var body: some View {
        Text(text)
            .font(.system(size: 12))
            .foregroundStyle(.primary)
            .lineLimit(4)
    }
}

struct DetailColumn: View {
    let phrase: HourPhrase

    func label(_ title: String) -> some View {
        Text(title)
            .font(.system(size: 10, weight: .semibold))
            .tracking(0.6)
            .foregroundStyle(.secondary)
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 4) {
            if let when = phrase.when {
                label("USE IT WHEN")
                Text(when)
                    .font(.system(size: 12))
                    .foregroundStyle(.primary)
                    .lineLimit(3)
            }
            if let example = phrase.example {
                label("EXAMPLE")
                    .padding(.top, phrase.when == nil ? 0 : 6)
                MarkedText(example: example)
            }
            Spacer(minLength: 0)
        }
    }
}

struct EvaWidgetView: View {
    @Environment(\.widgetFamily) var family
    let entry: EvaEntry

    var body: some View {
        Group {
            if let phrase = entry.phrase {
                if family == .systemMedium && (phrase.when != nil || phrase.example != nil) {
                    HStack(alignment: .top, spacing: 12) {
                        PhraseColumn(phrase: phrase)
                            .frame(width: 136)
                        Rectangle()
                            .fill(.secondary.opacity(0.25))
                            .frame(width: 1)
                        DetailColumn(phrase: phrase)
                            .frame(maxWidth: .infinity, alignment: .leading)
                    }
                } else {
                    PhraseColumn(phrase: phrase)
                        .frame(maxWidth: .infinity, alignment: .leading)
                }
            } else {
                VStack(alignment: .leading, spacing: 8) {
                    EvaMark()
                    Text("Open English Trainer once to see a phrase here.")
                        .font(.system(size: 13, weight: .semibold))
                        .foregroundStyle(.secondary)
                }
                .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
            }
        }
        .containerBackground(.fill.tertiary, for: .widget)
        .widgetURL(sayItLink)
    }
}

@main
struct EvaWidget: Widget {
    var body: some WidgetConfiguration {
        StaticConfiguration(kind: "EvaToday", provider: EvaProvider()) { entry in
            EvaWidgetView(entry: entry)
        }
        .configurationDisplayName("Phrase of the hour")
        .description("One phrase to use at work, a new one every hour. Tap it to say it in English.")
        .supportedFamilies([.systemSmall, .systemMedium])
    }
}
