
(make-music
  'SequentialMusic
  'elements
  (list (make-music
          'RestEvent
          'duration
          (ly:make-duration 0))
        (make-music 'BarCheck)
        (make-music
          'RestEvent
          'duration
          (ly:make-duration 1))
        (make-music
          'NoteEvent
          'duration
          (ly:make-duration 1)
          'pitch
          (ly:make-pitch 1 0))
        (make-music 'BarCheck)
        (make-music
          'RestEvent
          'duration
          (ly:make-duration 2))
        (make-music
          'NoteEvent
          'duration
          (ly:make-duration 2)
          'pitch
          (ly:make-pitch 1 0))
        (make-music
          'RestEvent
          'duration
          (ly:make-duration 1))
        (make-music 'BarCheck)
        (make-music
          'NoteEvent
          'duration
          (ly:make-duration 2)
          'pitch
          (ly:make-pitch 1 0))
        (make-music
          'RestEvent
          'duration
          (ly:make-duration 2))
        (make-music
          'RestEvent
          'duration
          (ly:make-duration 1))
        (make-music 'BarEvent 'bar-type "|.")))

