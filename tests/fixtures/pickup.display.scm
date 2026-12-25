
(make-music
  'SequentialMusic
  'elements
  (list (make-music
          'TimeSignatureMusic
          'beat-structure
          '()
          'denominator
          4
          'numerator
          3)
        (make-music
          'ContextSpeccedMusic
          'context-type
          'Timing
          'element
          (make-music
            'PartialSet
            'duration
            (ly:make-duration 2)))
        (make-music
          'NoteEvent
          'duration
          (ly:make-duration 2)
          'pitch
          (ly:make-pitch 0 2))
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
          (ly:make-pitch 0 5))
        (make-music 'BarCheck)
        (make-music
          'NoteEvent
          'duration
          (ly:make-duration 1 1)
          'pitch
          (ly:make-pitch 0 6))
        (make-music 'BarCheck)
        (make-music
          'TimeSignatureMusic
          'beat-structure
          '()
          'denominator
          4
          'numerator
          4)
        (make-music
          'ContextSpeccedMusic
          'context-type
          'Timing
          'element
          (make-music
            'PartialSet
            'duration
            (ly:make-duration 1 1)))
        (make-music
          'NoteEvent
          'duration
          (ly:make-duration 1)
          'pitch
          (ly:make-pitch 0 5))
        (make-music
          'NoteEvent
          'duration
          (ly:make-duration 2)
          'pitch
          (ly:make-pitch 0 4))
        (make-music 'BarCheck)
        (make-music
          'ContextSpeccedMusic
          'context-type
          'Timing
          'element
          (make-music
            'PartialSet
            'duration
            (ly:make-duration 3 0 2)))
        (make-music
          'RestEvent
          'duration
          (ly:make-duration 2))
        (make-music 'BarCheck)
        (make-music
          'TimeSignatureMusic
          'beat-structure
          '()
          'denominator
          4
          'numerator
          2)
        (make-music
          'NoteEvent
          'duration
          (ly:make-duration 1)
          'pitch
          (ly:make-pitch 0 4))
        (make-music 'BarEvent 'bar-type "|.")))

