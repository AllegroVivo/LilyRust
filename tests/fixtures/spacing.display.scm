
(make-music
  'SequentialMusic
  'elements
  (list (make-music
          'NoteEvent
          'duration
          (ly:make-duration 2)
          'pitch
          (ly:make-pitch 0 0))
        (make-music
          'NoteEvent
          'pitch
          (ly:make-pitch 1 0)
          'duration
          (ly:make-duration 2))
        (make-music
          'NoteEvent
          'pitch
          (ly:make-pitch 0 4)
          'duration
          (ly:make-duration 2))
        (make-music
          'NoteEvent
          'pitch
          (ly:make-pitch 0 6)
          'duration
          (ly:make-duration 2))
        (make-music 'BarCheck)
        (make-music
          'NoteEvent
          'duration
          (ly:make-duration 1)
          'pitch
          (ly:make-pitch 0 4))
        (make-music
          'NoteEvent
          'duration
          (ly:make-duration 2)
          'pitch
          (ly:make-pitch 0 0))
        (make-music
          'NoteEvent
          'duration
          (ly:make-duration 1 1)
          'pitch
          (ly:make-pitch 0 6))
        (make-music
          'NoteEvent
          'duration
          (ly:make-duration 2)
          'pitch
          (ly:make-pitch 0 6))
        (make-music
          'NoteEvent
          'duration
          (ly:make-duration 0)
          'pitch
          (ly:make-pitch 0 6))
        (make-music
          'NoteEvent
          'duration
          (ly:make-duration 2)
          'pitch
          (ly:make-pitch 0 6))
        (make-music 'BarCheck)
        (make-music
          'NoteEvent
          'duration
          (ly:make-duration 0 0 2)
          'pitch
          (ly:make-pitch 0 5))
        (make-music 'BarCheck)
        (make-music
          'TimeSignatureMusic
          'beat-structure
          '()
          'denominator
          4
          'numerator
          3)
        (make-music
          'NoteEvent
          'duration
          (ly:make-duration 2 0 1/16)
          'pitch
          (ly:make-pitch 1 0))
        (make-music
          'NoteEvent
          'duration
          (ly:make-duration 2 0 15/16)
          'pitch
          (ly:make-pitch 1 0))
        (make-music
          'RestEvent
          'duration
          (ly:make-duration 2))
        (make-music
          'NoteEvent
          'pitch
          (ly:make-pitch 0 6)
          'duration
          (ly:make-duration 2))
        (make-music 'BarCheck)
        (make-music
          'NoteEvent
          'duration
          (ly:make-duration 1 1)
          'pitch
          (ly:make-pitch 1 1))
        (make-music 'BarEvent 'bar-type "|.")))

