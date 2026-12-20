
(make-music
  'SequentialMusic
  'elements
  (list (make-music
          'TimeSignatureMusic
          'beat-structure
          '()
          'denominator
          2
          'numerator
          2)
        (make-music
          'NoteEvent
          'duration
          (ly:make-duration 1)
          'pitch
          (ly:make-pitch 1 0))
        (make-music
          'NoteEvent
          'duration
          (ly:make-duration 1)
          'pitch
          (ly:make-pitch 1 1))
        (make-music 'BarCheck)
        (make-music
          'NoteEvent
          'duration
          (ly:make-duration 0)
          'pitch
          (ly:make-pitch 1 2))
        (make-music 'BarCheck)
        (make-music
          'NoteEvent
          'duration
          (ly:make-duration 1)
          'pitch
          (ly:make-pitch 1 3))
        (make-music
          'RestEvent
          'duration
          (ly:make-duration 1))
        (make-music 'BarEvent 'bar-type "|.")))

