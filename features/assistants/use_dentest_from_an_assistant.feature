Feature: Use Dentest from an assistant
  People let an AI assistant use Dentest for them. The assistant is offered the use cases as tools
  and uses them with the rights of the person it acts for.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And Bob is a member of the project "Rocket" with the permission read
    And "root of Rocket" contains the folder "Specs"
    And "Specs" contains the feature "Sign up"
    And "Sign up" has the scenario "Signing up"

  Scenario: The assistant is offered the use cases as tools
    Given I am signed in as Alice
    When my assistant looks at its tools
    Then the assistant is offered these tools:
      | RenameProject   |
      | ShowFeature     |
      | RenameScenario  |
      | CreateStep      |
      | ListMyProjects  |
    And the assistant knows that RenameScenario needs:
      | featureId  |
      | scenarioId |
      | title      |
    And the assistant knows what StepPartInput is, to use CreateStep

  Scenario: The assistant is not offered what manages accounts
    Given I am signed in as Alice
    When my assistant looks at its tools
    Then the assistant is not offered these tools:
      | Register                    |
      | Login                       |
      | RequestPasswordReset        |
      | ResetPassword               |
      | CloseMyAccount              |
      | UpdateMyPersonalInformation |
      | RegisterAssistant           |
      | ListMyAssistants            |
      | DisconnectAssistant         |
      | CreateAccessToken           |
      | ListMyAccessTokens          |
      | RevokeAccessToken           |

  Scenario: The assistant knows which tools only read
    Given I am signed in as Alice
    When my assistant looks at its tools
    Then the assistant knows that these tools only read:
      | ShowFeature       |
      | ListMyProjects    |
      | SearchUsers       |
      | PullFeatures      |
      | RevealMyPullToken |
      | WhoAmI            |
    And the assistant knows that these tools change things:
      | RenameScenario |
      | DeleteFeature  |
      | CreateProject  |

  Scenario: The assistant edits a feature for its user
    Given I am signed in as Alice
    When my assistant wants to rename the scenario with:
      | feature  | Sign up     |
      | scenario | Signing up  |
      | title    | Registering |
    Then the answer contains:
      | scenarios | Registering |

  Scenario: The assistant uses tools that take nothing
    Given I am signed in as Alice
    When my assistant wants to list my projects
    Then the answer lists:
      | title  |
      | Rocket |

  Scenario: The assistant reads what its user may read
    Given I am signed in as Bob
    When my assistant wants to show the feature with:
      | feature | Sign up |
    Then the answer contains:
      | title     | Sign up    |
      | scenarios | Signing up |

  Scenario: The assistant is refused what its user is refused
    Given I am signed in as Bob
    When my assistant wants to rename the scenario with:
      | feature  | Sign up     |
      | scenario | Signing up  |
      | title    | Registering |
    Then it fails because I am not allowed to write in the project

  Scenario: The assistant of someone signed out is asked to authenticate
    Given I am not signed in
    When my assistant tries to list my projects
    Then my assistant is asked to authenticate

  Scenario: The assistant hears why its arguments are wrong
    Given I am signed in as Alice
    When my assistant wants to add a scenario with:
      | feature | Sign up |
    Then it fails because the params are invalid
