Feature: Login
  A registered person logs in with their username or their email, and their password.

  Background:
    Given these people are registered:
      | username | email             | password      |
      | Alice    | alice@example.com | correct horse |

  Scenario: Logging in with the username
    When I want to login with:
      | subject  | Alice         |
      | password | correct horse |
    Then the answer contains:
      | token | token of Alice |

  Scenario: Logging in with the email
    When I want to login with:
      | subject  | alice@example.com |
      | password | correct horse     |
    Then the answer contains:
      | token | token of Alice |

  Scenario: The password is wrong
    When I want to login with:
      | subject  | Alice          |
      | password | battery staple |
    Then it fails because the credentials are invalid

  Scenario: Nobody has this username or email
    When I want to login with:
      | subject  | Bob           |
      | password | correct horse |
    Then it fails because the credentials are invalid
