# Words used across the app.

count-conversations =
    { $n ->
        [one] { $n } konverzace
        [few] { $n } konverzace
        [many] { $n } konverzace
       *[other] { $n } konverzací
    }

# For screen readers: the colour swatch that picks no colour of its own (a label's
# automatic tint, an account's own colour).
color-automatic-a11y = Automatická

# For screen readers: between the parts of something said as one phrase ("Unread, Ana,
# Lunch"), and between two sentences said one after the other ("Today. Failed"), in the
# language's own punctuation. Quoted, so their spaces are kept.
spoken-separator-a11y = { ", " }
spoken-sentence-separator-a11y = { ". " }
