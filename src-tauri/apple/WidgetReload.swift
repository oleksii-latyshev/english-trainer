import WidgetKit

@_cdecl("english_trainer_reload_widgets")
public func englishTrainerReloadWidgets() {
    WidgetCenter.shared.reloadAllTimelines()
}
