
(make-music
  'SequentialMusic
  'elements
  (list (make-music
          'KeyChangeEvent
          'pitch-alist
          (list (cons 4 0)
                (cons 5 0)
                (cons 6 0)
                (cons 0 0)
                (cons 1 0)
                (cons 2 0)
                (cons 3 1/2))
          'tonic
          (ly:make-pitch -1 4))
        (make-music
          'NoteEvent
          'duration
          (ly:make-duration 1)
          'pitch
          (ly:make-pitch 0 4))
        (make-music
          'KeyChangeEvent
          'pitch-alist
          (list (cons 1 0)
                (cons 2 0)
                (cons 3 1/2)
                (cons 4 0)
                (cons 5 0)
                (cons 6 0)
                (cons 0 1/2))
          'tonic
          (ly:make-pitch -1 1))
        (make-music
          'NoteEvent
          'pitch
          (ly:make-pitch 1 1)
          'duration
          (ly:make-duration 1))
        (make-music 'BarCheck)
        (make-music
          'KeyChangeEvent
          'pitch-alist
          (list (cons 5 0)
                (cons 6 0)
                (cons 0 1/2)
                (cons 1 0)
                (cons 2 0)
                (cons 3 1/2)
                (cons 4 1/2))
          'tonic
          (ly:make-pitch -1 5))
        (make-music
          'NoteEvent
          'duration
          (ly:make-duration 2)
          'pitch
          (ly:make-pitch 0 5))
        (make-music
          'KeyChangeEvent
          'pitch-alist
          (list (cons 2 0)
                (cons 3 1/2)
                (cons 4 1/2)
                (cons 5 0)
                (cons 6 0)
                (cons 0 1/2)
                (cons 1 1/2))
          'tonic
          (ly:make-pitch -1 2))
        (make-music
          'NoteEvent
          'pitch
          (ly:make-pitch 0 6)
          'duration
          (ly:make-duration 2))
        (make-music
          'KeyChangeEvent
          'pitch-alist
          (list (cons 6 0)
                (cons 0 1/2)
                (cons 1 1/2)
                (cons 2 0)
                (cons 3 1/2)
                (cons 4 1/2)
                (cons 5 1/2))
          'tonic
          (ly:make-pitch -1 6))
        (make-music
          'NoteEvent
          'duration
          (ly:make-duration 1)
          'pitch
          (ly:make-pitch 0 6))
        (make-music 'BarCheck)
        (make-music
          'KeyChangeEvent
          'pitch-alist
          (list (cons 3 1/2)
                (cons 4 1/2)
                (cons 5 1/2)
                (cons 6 0)
                (cons 0 1/2)
                (cons 1 1/2)
                (cons 2 1/2))
          'tonic
          (ly:make-pitch -1 3 1/2))
        (make-music
          'NoteEvent
          'duration
          (ly:make-duration 0)
          'pitch
          (ly:make-pitch 1 3 1/2))
        (make-music 'BarCheck)
        (make-music
          'KeyChangeEvent
          'pitch-alist
          (list (cons 6 0)
                (cons 0 1/2)
                (cons 1 1/2)
                (cons 2 0)
                (cons 3 1/2)
                (cons 4 1/2)
                (cons 5 1/2))
          'tonic
          (ly:make-pitch -1 6))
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
          (ly:make-duration 1 1)
          'pitch
          (ly:make-pitch 1 3 1/2))
        (make-music 'BarCheck)
        (make-music
          'KeyChangeEvent
          'pitch-alist
          (list (cons 3 0)
                (cons 4 0)
                (cons 5 0)
                (cons 6 -1/2)
                (cons 0 0)
                (cons 1 0)
                (cons 2 0))
          'tonic
          (ly:make-pitch -1 3))
        (make-music
          'TimeSignatureMusic
          'beat-structure
          '()
          'denominator
          4
          'numerator
          4)
        (make-music
          'RestEvent
          'duration
          (ly:make-duration 2))
        (make-music
          'KeyChangeEvent
          'pitch-alist
          (list (cons 6 -1/2)
                (cons 0 0)
                (cons 1 0)
                (cons 2 -1/2)
                (cons 3 0)
                (cons 4 0)
                (cons 5 0))
          'tonic
          (ly:make-pitch -1 6 -1/2))
        (make-music
          'RestEvent
          'duration
          (ly:make-duration 1 1))
        (make-music 'BarCheck)
        (make-music
          'KeyChangeEvent
          'pitch-alist
          (list (cons 2 -1/2)
                (cons 3 0)
                (cons 4 0)
                (cons 5 -1/2)
                (cons 6 -1/2)
                (cons 0 0)
                (cons 1 0))
          'tonic
          (ly:make-pitch -1 2 -1/2))
        (make-music
          'NoteEvent
          'duration
          (ly:make-duration 0)
          'pitch
          (ly:make-pitch 0 6 -1/2))
        (make-music 'BarCheck)
        (make-music
          'KeyChangeEvent
          'pitch-alist
          (list (cons 2 -1/2)
                (cons 3 0)
                (cons 4 0)
                (cons 5 -1/2)
                (cons 6 -1/2)
                (cons 0 0)
                (cons 1 0))
          'tonic
          (ly:make-pitch -1 2 -1/2))
        (make-music
          'NoteEvent
          'pitch
          (ly:make-pitch 0 6 -1/2)
          'duration
          (ly:make-duration 0))
        (make-music 'BarCheck)
        (make-music
          'KeyChangeEvent
          'pitch-alist
          (list (cons 0 0)
                (cons 1 0)
                (cons 2 0)
                (cons 3 0)
                (cons 4 0)
                (cons 5 0)
                (cons 6 0))
          'tonic
          (ly:make-pitch -1 0))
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
          (ly:make-pitch 0 6))
        (make-music 'BarCheck)
        (make-music
          'KeyChangeEvent
          'pitch-alist
          (list (cons 5 -1/2)
                (cons 6 -1/2)
                (cons 0 0)
                (cons 1 -1/2)
                (cons 2 -1/2)
                (cons 3 0)
                (cons 4 0))
          'tonic
          (ly:make-pitch -1 5 -1/2))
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
          (ly:make-duration 1)
          'pitch
          (ly:make-pitch 0 6 -1/2))
        (make-music
          'KeyChangeEvent
          'pitch-alist
          (list (cons 0 0)
                (cons 1 0)
                (cons 2 0)
                (cons 3 0)
                (cons 4 0)
                (cons 5 0)
                (cons 6 0))
          'tonic
          (ly:make-pitch -1 0))
        (make-music
          'NoteEvent
          'pitch
          (ly:make-pitch 0 6)
          'duration
          (ly:make-duration 1))
        (make-music 'BarCheck)
        (make-music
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
                    "clefs.F"
                    'symbol
                    'clefGlyph)
                  (make-music
                    'PropertySet
                    'value
                    6
                    'symbol
                    'middleCClefPosition)
                  (make-music
                    'PropertySet
                    'value
                    2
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
          'KeyChangeEvent
          'pitch-alist
          (list (cons 0 0)
                (cons 1 0)
                (cons 2 0)
                (cons 3 0)
                (cons 4 0)
                (cons 5 0)
                (cons 6 0))
          'tonic
          (ly:make-pitch -1 0))
        (make-music
          'NoteEvent
          'duration
          (ly:make-duration 2)
          'pitch
          (ly:make-pitch -1 2))
        (make-music
          'NoteEvent
          'pitch
          (ly:make-pitch -1 2)
          'duration
          (ly:make-duration 2))
        (make-music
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
                    "clefs.C"
                    'symbol
                    'clefGlyph)
                  (make-music
                    'PropertySet
                    'value
                    0
                    'symbol
                    'middleCClefPosition)
                  (make-music
                    'PropertySet
                    'value
                    0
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
          'KeyChangeEvent
          'pitch-alist
          (list (cons 0 0)
                (cons 1 0)
                (cons 2 0)
                (cons 3 0)
                (cons 4 0)
                (cons 5 0)
                (cons 6 0))
          'tonic
          (ly:make-pitch -1 0))
        (make-music
          'NoteEvent
          'pitch
          (ly:make-pitch 0 2)
          'duration
          (ly:make-duration 2))
        (make-music
          'NoteEvent
          'pitch
          (ly:make-pitch 0 2)
          'duration
          (ly:make-duration 2))
        (make-music 'BarCheck)
        (make-music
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
          'KeyChangeEvent
          'pitch-alist
          (list (cons 0 0)
                (cons 1 0)
                (cons 2 0)
                (cons 3 0)
                (cons 4 0)
                (cons 5 0)
                (cons 6 0))
          'tonic
          (ly:make-pitch -1 0))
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
          (ly:make-duration 2)
          'pitch
          (ly:make-pitch 0 4))
        (make-music
          'NoteEvent
          'pitch
          (ly:make-pitch 0 4)
          'duration
          (ly:make-duration 2))
        (make-music 'BarCheck)
        (make-music
          'KeyChangeEvent
          'pitch-alist
          (list (cons 1 -1/2)
                (cons 2 -1/2)
                (cons 3 0)
                (cons 4 -1/2)
                (cons 5 -1/2)
                (cons 6 -1/2)
                (cons 0 0))
          'tonic
          (ly:make-pitch -1 1 -1/2))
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
          (ly:make-pitch 0 2 -1/2))
        (make-music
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
                    "clefs.F"
                    'symbol
                    'clefGlyph)
                  (make-music
                    'PropertySet
                    'value
                    6
                    'symbol
                    'middleCClefPosition)
                  (make-music
                    'PropertySet
                    'value
                    2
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
          'KeyChangeEvent
          'pitch-alist
          (list (cons 6 -1/2)
                (cons 0 0)
                (cons 1 -1/2)
                (cons 2 -1/2)
                (cons 3 0)
                (cons 4 -1/2)
                (cons 5 -1/2))
          'tonic
          (ly:make-pitch -1 6 -1/2))
        (make-music
          'NoteEvent
          'pitch
          (ly:make-pitch -1 3)
          'duration
          (ly:make-duration 2))
        (make-music
          'KeyChangeEvent
          'pitch-alist
          (list (cons 0 0)
                (cons 1 0)
                (cons 2 0)
                (cons 3 0)
                (cons 4 0)
                (cons 5 0)
                (cons 6 0))
          'tonic
          (ly:make-pitch -1 0))
        (make-music
          'NoteEvent
          'duration
          (ly:make-duration 1)
          'pitch
          (ly:make-pitch -1 4))
        (make-music 'BarCheck)
        (make-music
          'KeyChangeEvent
          'pitch-alist
          (list (cons 4 -1/2)
                (cons 5 -1/2)
                (cons 6 -1/2)
                (cons 0 -1/2)
                (cons 1 -1/2)
                (cons 2 -1/2)
                (cons 3 0))
          'tonic
          (ly:make-pitch -1 4 -1/2))
        (make-music 'BarEvent 'bar-type "||")
        (make-music
          'NoteEvent
          'duration
          (ly:make-duration 0)
          'pitch
          (ly:make-pitch -1 4 -1/2))
        (make-music 'BarCheck)
        (make-music
          'KeyChangeEvent
          'pitch-alist
          (list (cons 1 0)
                (cons 2 0)
                (cons 3 0)
                (cons 4 0)
                (cons 5 0)
                (cons 6 -1/2)
                (cons 0 0))
          'tonic
          (ly:make-pitch -1 1))
        (make-music
          'NoteEvent
          'duration
          (ly:make-duration 1)
          'pitch
          (ly:make-pitch -1 1))
        (make-music 'BarEvent 'bar-type ".|:")
        (make-music
          'KeyChangeEvent
          'pitch-alist
          (list (cons 3 0)
                (cons 4 0)
                (cons 5 0)
                (cons 6 0)
                (cons 0 0)
                (cons 1 0)
                (cons 2 0))
          'tonic
          (ly:make-pitch -1 3))
        (make-music
          'NoteEvent
          'pitch
          (ly:make-pitch -1 3)
          'duration
          (ly:make-duration 1))
        (make-music 'BarCheck)
        (make-music 'BarEvent 'bar-type "")
        (make-music
          'KeyChangeEvent
          'pitch-alist
          (list (cons 0 0)
                (cons 1 0)
                (cons 2 0)
                (cons 3 0)
                (cons 4 0)
                (cons 5 0)
                (cons 6 0))
          'tonic
          (ly:make-pitch -1 0))
        (make-music
          'NoteEvent
          'duration
          (ly:make-duration 0)
          'pitch
          (ly:make-pitch 0 0))
        (make-music 'BarCheck)
        (make-music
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
          'KeyChangeEvent
          'pitch-alist
          (list (cons 4 0)
                (cons 5 0)
                (cons 6 0)
                (cons 0 0)
                (cons 1 0)
                (cons 2 0)
                (cons 3 1/2))
          'tonic
          (ly:make-pitch -1 4))
        (make-music 'BarEvent 'bar-type ":|.")
        (make-music
          'NoteEvent
          'duration
          (ly:make-duration 1)
          'pitch
          (ly:make-pitch 0 4))
        (make-music
          'KeyChangeEvent
          'pitch-alist
          (list (cons 3 0)
                (cons 4 0)
                (cons 5 0)
                (cons 6 -1/2)
                (cons 0 0)
                (cons 1 0)
                (cons 2 0))
          'tonic
          (ly:make-pitch -1 3))
        (make-music
          'NoteEvent
          'pitch
          (ly:make-pitch 0 4)
          'duration
          (ly:make-duration 1))
        (make-music 'BarCheck)
        (make-music 'BarEvent 'bar-type "")
        (make-music
          'KeyChangeEvent
          'pitch-alist
          (list (cons 2 0)
                (cons 3 1/2)
                (cons 4 0)
                (cons 5 0)
                (cons 6 0)
                (cons 0 0)
                (cons 1 0))
          'tonic
          (ly:make-pitch -1 2))
        (make-music
          'NoteEvent
          'duration
          (ly:make-duration 1)
          'pitch
          (ly:make-pitch 0 4))
        (make-music
          'KeyChangeEvent
          'pitch-alist
          (list (cons 5 0)
                (cons 6 0)
                (cons 0 0)
                (cons 1 0)
                (cons 2 0)
                (cons 3 0)
                (cons 4 0))
          'tonic
          (ly:make-pitch -1 5))
        (make-music
          'NoteEvent
          'duration
          (ly:make-duration 1)
          'pitch
          (ly:make-pitch 0 4))
        (make-music 'BarEvent 'bar-type "|.")
        (make-music
          'KeyChangeEvent
          'pitch-alist
          (list (cons 6 0)
                (cons 0 1/2)
                (cons 1 0)
                (cons 2 0)
                (cons 3 1/2)
                (cons 4 0)
                (cons 5 0))
          'tonic
          (ly:make-pitch -1 6))))

