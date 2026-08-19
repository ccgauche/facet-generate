
public struct SignInView {
    public var userId: UserId

    public init(userId: UserId) {
        self.userId = userId
    }
}

public struct UserId {
    public var value: String

    public init(value: String) {
        self.value = value
    }
}

public struct UserIdWrapper {
    public var value: UserId

    public init(value: UserId) {
        self.value = value
    }
}
