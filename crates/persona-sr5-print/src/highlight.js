// While Acrobat highlights form fields it draws the boxes to tick itself. The highlight is a
// setting of the reader's for all files, so the last open sheet puts it back.
this.disclosed = true; // Else the other sheets don't see this one.
var sheet = this.path;
var otherSheets = function () {
    return app.activeDocs.filter(function (doc) {
        return doc.path != sheet && doc.highlightBefore !== undefined;
    });
};
var highlightBefore = otherSheets().length ? otherSheets()[0].highlightBefore : app.runtimeHighlight;
app.runtimeHighlight = false;
var restoreHighlight = function () {
    if (!otherSheets().length) app.runtimeHighlight = highlightBefore;
};
