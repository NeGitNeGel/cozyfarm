"""Prints miniquad's Java activity made ready for the game. Usage: activity.py path/to/MainActivity.java

Android may close the activity and make a new one in the same process (at first start on a fresh phone, or when it needs
room). miniquad starts its game thread in every onCreate, and a second one stops the first with a failed assert. So the
view and the thread behind it live as long as the process, and a new activity takes them over; to the game that looks
like coming back from the background. Only when the player really leaves does the process end.
"""
import sys

CHANGES = [
    ("TARGET_PACKAGE_NAME", "com.cozyfarm.test"),
    ("LIBRARY_NAME", "cozyfarm"),
    ("    //% MAIN_ACTIVITY_BODY\n", "    private static QuadSurface game;\n"),
    ("        view = new QuadSurface(this);\n", """        boolean first = game == null;
        if (first) {
            game = new QuadSurface(this);
        } else if (game.getParent() != null) {
            ((android.view.ViewGroup) game.getParent()).removeView(game);
        }
        view = game;
"""),
    ("        QuadNative.activityOnCreate(this);\n", "        if (first) QuadNative.activityOnCreate(this);\n"),
    ("        QuadNative.activityOnDestroy();\n", """        if (isFinishing()) {
            QuadNative.activityOnDestroy();
            android.os.Process.killProcess(android.os.Process.myPid());
        }
"""),
]

text = open(sys.argv[1]).read()
for old, new in CHANGES:
    if text.count(old) != 1:
        sys.exit(f"miniquad's activity changed: {old.strip()!r} is there {text.count(old)} times")
    text = text.replace(old, new)
print(text, end="")
