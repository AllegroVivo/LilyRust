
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
          'force-accidental
          #t
          'duration
          (ly:make-duration 2)
          'pitch
          (ly:make-pitch 0 0))
        (make-music
          'NoteEvent
          'force-accidental
          #t
          'cautionary
          #t
          'duration
          (ly:make-duration 2)
          'pitch
          (ly:make-pitch 0 3 1/2))
        (make-music
          'NoteEvent
          'force-accidental
          #t
          'duration
          (ly:make-duration 3 1)
          'pitch
          (ly:make-pitch 0 0 1/2))
        (make-music
          'NoteEvent
          'force-accidental
          #t
          'duration
          (ly:make-duration 4)
          'pitch
          (ly:make-pitch 0 3))
        (make-music 'BarCheck)
        (make-music
          'RelativeOctaveMusic
          'element
          (make-music
            'SequentialMusic
            'elements
            (list (make-music
                    'NoteEvent
                    'force-accidental
                    #t
                    'cautionary
                    #t
                    'duration
                    (ly:make-duration 2)
                    'pitch
                    (ly:make-pitch 0 3))
                  (make-music
                    'NoteEvent
                    'force-accidental
                    #t
                    'cautionary
                    #t
                    'duration
                    (ly:make-duration 1)
                    'pitch
                    (ly:make-pitch 0 4))
                  (make-music
                    'NoteEvent
                    'duration
                    (ly:make-duration 2)
                    'pitch
                    (ly:make-pitch 0 3)))))
        (make-music 'BarCheck)
        (make-music
          'NoteEvent
          'force-accidental
          #t
          'duration
          (ly:make-duration 2)
          'pitch
          (ly:make-pitch 1 0 -1))
        (make-music
          'NoteEvent
          'force-accidental
          #t
          'duration
          (ly:make-duration 2)
          'pitch
          (ly:make-pitch 1 0 -1/2))
        (make-music
          'NoteEvent
          'force-accidental
          #t
          'cautionary
          #t
          'duration
          (ly:make-duration 2)
          'pitch
          (ly:make-pitch 1 0 -1/2))
        (make-music
          'NoteEvent
          'pitch
          (ly:make-pitch 1 0 -1/2)
          'duration
          (ly:make-duration 2))))

