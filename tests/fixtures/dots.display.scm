
(make-music
  'RelativeOctaveMusic
  'element
  (make-music
    'SequentialMusic
    'elements
    (list (make-music
            'NoteEvent
            'duration
            (ly:make-duration 1 1)
            'pitch
            (ly:make-pitch 1 0))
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
            (ly:make-duration 2 1)
            'pitch
            (ly:make-pitch 0 5))
          (make-music
            'NoteEvent
            'duration
            (ly:make-duration 2 1)
            'pitch
            (ly:make-pitch 0 4))
          (make-music
            'NoteEvent
            'duration
            (ly:make-duration 2)
            'pitch
            (ly:make-pitch 0 3))
          (make-music 'BarCheck)
          (make-music
            'NoteEvent
            'duration
            (ly:make-duration 0)
            'pitch
            (ly:make-pitch 0 2))
          (make-music 'BarEvent 'bar-type "|."))))

