
(make-music
  'RelativeOctaveMusic
  'element
  (make-music
    'SequentialMusic
    'elements
    (list (make-music
            'ContextSpeccedMusic
            'context-type
            'Staff
            'element
            (make-music
              'SequentialMusic
              'elements
              (list (make-music
                      'PropertySet
                      'value
                      "clefs.G"
                      'symbol
                      'clefGlyph)
                    (make-music
                      'PropertySet
                      'value
                      -6
                      'symbol
                      'middleCClefPosition)
                    (make-music
                      'PropertySet
                      'value
                      -2
                      'symbol
                      'clefPosition)
                    (make-music
                      'PropertySet
                      'value
                      0
                      'symbol
                      'clefTransposition)
                    (make-music
                      'PropertySet
                      'value
                      'default
                      'symbol
                      'clefTranspositionStyle)
                    (make-music
                      'ApplyContext
                      'procedure
                      ly:set-middle-C!))))
          (make-music
            'TimeSignatureMusic
            'beat-structure
            '()
            'denominator
            4
            'numerator
            4)
          (make-music
            'NoteEvent
            'duration
            (ly:make-duration 2)
            'pitch
            (ly:make-pitch 0 0))
          (make-music
            'NoteEvent
            'pitch
            (ly:make-pitch 0 1)
            'duration
            (ly:make-duration 2))
          (make-music
            'NoteEvent
            'pitch
            (ly:make-pitch 0 2)
            'duration
            (ly:make-duration 2))
          (make-music
            'NoteEvent
            'pitch
            (ly:make-pitch 0 3)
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
            'pitch
            (ly:make-pitch 0 4)
            'duration
            (ly:make-duration 1))
          (make-music 'BarCheck)
          (make-music
            'NoteEvent
            'duration
            (ly:make-duration 2)
            'pitch
            (ly:make-pitch 0 5))
          (make-music
            'NoteEvent
            'pitch
            (ly:make-pitch 0 5)
            'duration
            (ly:make-duration 2))
          (make-music
            'NoteEvent
            'pitch
            (ly:make-pitch 0 5)
            'duration
            (ly:make-duration 2))
          (make-music
            'NoteEvent
            'pitch
            (ly:make-pitch 0 5)
            'duration
            (ly:make-duration 2))
          (make-music 'BarCheck)
          (make-music
            'NoteEvent
            'duration
            (ly:make-duration 0)
            'pitch
            (ly:make-pitch 0 4))
          (make-music 'BarEvent 'bar-type "|."))))

