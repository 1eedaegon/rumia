import XCTest

final class DeliveryTests: XCTestCase {
    func testDeliveryFromStartToEnd() {
        let app = XCUIApplication(bundleIdentifier: "dev.rumia.delivery")
        app.launch()
        runDelivery(app)
        app.buttons["Use custom layout"].tap()
        runDelivery(app)
    }

    private func runDelivery(_ app: XCUIApplication) {
        let start = app.buttons["Start delivery"]
        XCTAssertTrue(start.waitForExistence(timeout: 30))
        start.tap()
        let update = app.buttons["Mark delivered"]
        XCTAssertTrue(update.waitForExistence(timeout: 15), app.debugDescription)
        update.tap()
        let end = app.buttons["End activity"]
        XCTAssertTrue(end.waitForExistence(timeout: 15), app.debugDescription)
        end.tap()
        XCTAssertTrue(start.waitForExistence(timeout: 15))
        XCTAssertTrue(app.staticTexts["Ended"].exists)
    }
}
