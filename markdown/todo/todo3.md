for NonEmptyStack and NonEmptyVecDeque, expose a policy
- Isolate // The default policy. the element is stored apart, + the inner data structure (NonEmptyStack, NonEmptyVecDeque) 
- Contiguous // Just wrap the inner data structure. This mean it will also allocate