Spatial v3:

remove the policy about if an operation is valid or not.
Should be a dedicated type for that.

Policy are special, because they need context: at least a reference to somethings +
- Do a policy only need to have a reference to the whole spatial env/entity (in that case rip multi threading)
- Or do it need a policy only with near by entity in an X Chebyshev distance radius ? (in that case it's ok for multi threading.)