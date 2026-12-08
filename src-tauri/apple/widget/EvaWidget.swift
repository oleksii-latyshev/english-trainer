import AppIntents
import Darwin
import SwiftUI
import WidgetKit

struct WidgetCard: Codable, Hashable {
    let kind: String
    let title: String
    let meaning: String
    let example: String
}

struct WidgetSnapshot: Codable {
    let cards: [WidgetCard]
    let due_count: Int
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

enum CardPosition {
    static let key = "card-position"

    static var current: Int { UserDefaults.standard.integer(forKey: key) }

    static func advance() { UserDefaults.standard.set(current + 1, forKey: key) }
}

struct NextCardIntent: AppIntent {
    static let title: LocalizedStringResource = "Next card"

    func perform() async throws -> some IntentResult {
        CardPosition.advance()
        return .result()
    }
}

struct EvaEntry: TimelineEntry {
    let date: Date
    let card: WidgetCard?
    let dueCount: Int
}

struct EvaProvider: TimelineProvider {
    func entry() -> EvaEntry {
        let snapshot = SnapshotFile.read()
        let cards = snapshot?.cards ?? []
        let card = cards.isEmpty ? nil : cards[CardPosition.current % cards.count]
        return EvaEntry(date: .now, card: card, dueCount: snapshot?.due_count ?? 0)
    }

    func placeholder(in context: Context) -> EvaEntry {
        EvaEntry(
            date: .now,
            card: WidgetCard(
                kind: "construction",
                title: "It turns out (that) …",
                meaning: "You found out something you didn't expect.",
                example: "It turns out the bug was in the cache."
            ),
            dueCount: 0
        )
    }

    func getSnapshot(in context: Context, completion: @escaping (EvaEntry) -> Void) {
        completion(context.isPreview ? placeholder(in: context) : entry())
    }

    func getTimeline(in context: Context, completion: @escaping (Timeline<EvaEntry>) -> Void) {
        let nextHour = Date.now.addingTimeInterval(60 * 60)
        completion(Timeline(entries: [entry()], policy: .after(nextHour)))
    }
}

let checkInLink = URL(string: "english-trainer://check-in")!
let sky = Color(red: 108 / 255, green: 196 / 255, blue: 1)
let onSky = Color(red: 4 / 255, green: 25 / 255, blue: 44 / 255)

struct PractiseButton: View {
    var body: some View {
        Link(destination: checkInLink) {
            Label("Practise now", systemImage: "mic.fill")
                .font(.system(size: 12, weight: .bold))
                .frame(maxWidth: .infinity, minHeight: 30)
                .foregroundStyle(onSky)
                .background(Capsule().fill(sky))
        }
    }
}

struct CardText: View {
    let card: WidgetCard
    let showsExample: Bool

    var body: some View {
        VStack(alignment: .leading, spacing: 4) {
            Text(card.kind == "due" ? "DUE TODAY" : "TODAY")
                .font(.system(size: 10, weight: .bold))
                .foregroundStyle(sky.opacity(0.85))
            Text(card.title)
                .font(.system(size: 17, weight: .bold))
                .lineLimit(2)
                .minimumScaleFactor(0.8)
            Text(card.meaning)
                .font(.system(size: 11))
                .foregroundStyle(.secondary)
                .lineLimit(3)
            if showsExample && !card.example.isEmpty {
                Text(card.example)
                    .font(.system(size: 11))
                    .lineLimit(2)
            }
        }
    }
}

struct EvaWidgetView: View {
    @Environment(\.widgetFamily) var family
    let entry: EvaEntry

    var body: some View {
        Group {
            if let card = entry.card {
                if family == .systemMedium {
                    HStack(alignment: .top, spacing: 12) {
                        CardText(card: card, showsExample: true)
                            .frame(maxWidth: .infinity, alignment: .leading)
                        VStack(spacing: 8) {
                            if entry.dueCount > 0 {
                                VStack(alignment: .leading, spacing: 0) {
                                    Text("\(entry.dueCount)").font(.system(size: 20, weight: .bold))
                                    Text("due today").font(.system(size: 10)).foregroundStyle(.secondary)
                                }
                                .frame(maxWidth: .infinity, alignment: .leading)
                            }
                            Spacer(minLength: 0)
                            PractiseButton()
                            Button(intent: NextCardIntent()) {
                                Text("Next").font(.system(size: 12, weight: .semibold))
                                    .frame(maxWidth: .infinity, minHeight: 26)
                            }
                            .buttonStyle(.plain)
                            .background(Capsule().fill(.white.opacity(0.12)))
                        }
                        .frame(width: 112)
                    }
                } else {
                    VStack(alignment: .leading, spacing: 8) {
                        CardText(card: card, showsExample: false)
                        Spacer(minLength: 0)
                        PractiseButton()
                    }
                }
            } else {
                Text("Open English Trainer once to see today's construction here.")
                    .font(.system(size: 13, weight: .semibold))
            }
        }
        .containerBackground(for: .widget) {
            LinearGradient(
                colors: [Color(red: 0.09, green: 0.11, blue: 0.17), Color(red: 0.12, green: 0.1, blue: 0.22)],
                startPoint: .topLeading,
                endPoint: .bottomTrailing
            )
        }
        .widgetURL(checkInLink)
    }
}

@main
struct EvaWidget: Widget {
    var body: some WidgetConfiguration {
        StaticConfiguration(kind: "EvaToday", provider: EvaProvider()) { entry in
            EvaWidgetView(entry: entry)
        }
        .configurationDisplayName("Eva today")
        .description("Today's construction and what is due, with a one-click check-in.")
        .supportedFamilies([.systemSmall, .systemMedium])
    }
}
