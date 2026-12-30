drawing-upgrade-topic = Drawing
drawing-upgrade-title = Your drawings need preparing again
drawing-upgrade-why = Why:
drawing-upgrade-model = Drawing now finds the subject of each wallpaper with a new model that is far more accurate. Hair, hands and fine edges stay whole instead of being cut off or missed.
drawing-upgrade-cleared = { $count ->
    [one] A drawing is made for one set of models, so the { $count } you prepared with the old ones cannot be reused and was cleared.
   *[other] A drawing is made for one set of models, so the { $count } you prepared with the old ones cannot be reused and were cleared.
    }
drawing-upgrade-recipe = { $count ->
    [one] Drawing now makes drawings in a new way, so the { $count } you prepared before cannot be reused and was cleared.
   *[other] Drawing now makes drawings in a new way, so the { $count } you prepared before cannot be reused and were cleared.
    }
drawing-upgrade-until = Until a wallpaper is prepared again, it uses your normal transition. You can also prepare them later in Settings > Wallpapers.
drawing-upgrade-later = Later
drawing-upgrade-prepare = Prepare all { $count }
drawing-upgrade-choose-title = Choose how to prepare drawings
drawing-upgrade-no-gpu = Drawing now finds the subject of each wallpaper with a new model that is far more accurate, but it is made for a graphics card. None was found here that can run it.
drawing-upgrade-processor-lead = Use the processor:
drawing-upgrade-processor-text = the same new results. Up to { $seconds } seconds and { $memory } GB of free memory per wallpaper while it prepares.
drawing-upgrade-lighter-lead = Lighter pack:
drawing-upgrade-lighter-text = the models you used before, made for the processor. Up to { $memory } GB of memory, rougher subject outlines. Choosing it switches to the installed skwd-drawing-model-light package and prepares your drawings with it.
drawing-upgrade-lighter-install = the models you used before, made for the processor. Up to { $memory } GB of memory, rougher subject outlines. Install the skwd-drawing-model-light package first, then choose its pack.json in the file window that opens.
drawing-upgrade-old = { $count ->
    [one] Your { $count } drawing was made with the old models, so either way it needs preparing again. You can change this later in Settings > Wallpapers.
   *[other] Your { $count } drawings were made with the old models, so either way they need preparing again. You can change this later in Settings > Wallpapers.
    }
drawing-upgrade-lighter = Lighter pack
drawing-upgrade-processor = Use processor
drawing-upgrade-preparing = Preparing drawings · { $done } of { $total }
drawing-upgrade-preparing-left = Preparing drawings · { $done } of { $total } · about { $minutes } min left
drawing-upgrade-pause = Pause
drawing-upgrade-resume = Resume
drawing-upgrade-fallback = This drawing is not prepared for the new subject model yet, so your normal transition played.
drawing-upgrade-better-title = A better drawing model is available
drawing-upgrade-better-why = You are using the lighter drawing pack. Your graphics card can run the full pack, which finds the subject far more accurately, so hair, hands and fine edges stay whole.
drawing-upgrade-better-card = You are using the lighter drawing pack. Your computer has a graphics card, which the full pack uses to find the subject far more accurately, so hair, hands and fine edges stay whole.
drawing-upgrade-better-again = Switching means your drawings are prepared again.
drawing-upgrade-better-install = To switch, install the skwd-drawing-model package with your package manager. Switching means your drawings are prepared again.
drawing-upgrade-switch = Switch
drawing-upgrade-got-it = Got it
drawing-upgrade-battery-title = Preparing on battery
drawing-upgrade-battery-why = Preparing drawings works the graphics card or processor hard and drains the battery faster.
drawing-upgrade-battery-then = If you wait, it continues on its own once this computer is plugged in. If you prepare on battery, you will not be asked again.
drawing-upgrade-battery-wait = Wait for power
drawing-upgrade-battery-prepare = Prepare on battery
drawing-upgrade-light-title = Using the lighter drawing pack
drawing-upgrade-light-why = The full drawing pack could not run on this computer, so Drawing uses the lighter pack instead. Subject outlines are a little rougher.
