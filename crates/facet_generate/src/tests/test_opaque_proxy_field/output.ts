type str = string;

export class SignInView {
    constructor (public user_id: UserId) {
    }
}

export class UserId {
    constructor (public value: str) {
    }
}

export class UserIdWrapper {
    constructor (public value: UserId) {
    }
}
