import XCTest

final class DeliveryTests: XCTestCase {
    func testDeliveryFromStartToEnd() {
        let app = XCUIApplication(bundleIdentifier: "dev.rumia.delivery")
        app.launch()
        runDelivery(app, inspectCard: true)
        app.buttons["Use progress template"].tap()
        runDelivery(app)
    }

    private func runDelivery(_ app: XCUIApplication, inspectCard: Bool = false) {
        let start = app.buttons["Start delivery"]
        XCTAssertTrue(start.waitForExistence(timeout: 30))
        start.tap()
        let update = app.buttons["Mark delivered"]
        // The first activity of a simulator that just booted has taken the system more than a minute to start.
        XCTAssertTrue(update.waitForExistence(timeout: 180), app.debugDescription)
        if inspectCard { captureCard("Arrives 14:32", in: app) }
        update.tap()
        if inspectCard {
            // The card replaces its layout by another, with values of its own.
            let receipt = app.buttons["Show receipt"]
            XCTAssertTrue(receipt.waitForExistence(timeout: 15), app.debugDescription)
            captureCard("Delivered 14:29", in: app)
            receipt.tap()
        }
        let end = app.buttons["End activity"]
        XCTAssertTrue(end.waitForExistence(timeout: 15), app.debugDescription)
        if inspectCard { captureCard("Signed 14:31", in: app) }
        end.tap()
        XCTAssertTrue(start.waitForExistence(timeout: 15))
        XCTAssertTrue(app.staticTexts["Ended"].exists)
    }

    private func captureCard(_ headline: String, in app: XCUIApplication) {
        let board = XCUIApplication(bundleIdentifier: "com.apple.springboard")
        let top = app.coordinate(withNormalizedOffset: .init(dx: 0.12, dy: 0.01))
        top.press(forDuration: 0.15, thenDragTo: app.coordinate(withNormalizedOffset: .init(dx: 0.12, dy: 0.82)))
        let allow = board.buttons["Allow"].firstMatch
        if allow.waitForExistence(timeout: 3) { allow.tap() }
        let text = board.descendants(matching: .any)
            .matching(NSPredicate(format: "label CONTAINS[c] %@", headline)).firstMatch
        // The system draws an update when it gets to it: within seconds on a quiet simulator, and one run still
        // had the card before it 15 seconds after the application's call had returned.
        XCTAssertTrue(text.waitForExistence(timeout: 60), board.debugDescription)
        let capture = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
        capture.name = headline
        capture.lifetime = .keepAlways
        add(capture)
        XCUIDevice.shared.press(.home)
        app.activate()
    }
}
